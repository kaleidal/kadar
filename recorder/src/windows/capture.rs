use std::sync::{Arc, Mutex};

use anyhow::Result;
use windows::{
    Foundation::TypedEventHandler,
    Graphics::{
        Capture::{
            Direct3D11CaptureFramePool, GraphicsCaptureAccess, GraphicsCaptureAccessKind,
            GraphicsCaptureItem, GraphicsCaptureSession,
        },
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
        SizeInt32,
    },
    Win32::{
        Foundation::{HWND, POINT},
        Graphics::{
            Direct3D11::ID3D11Texture2D,
            Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint},
        },
        System::WinRT::{
            Direct3D11::IDirect3DDxgiInterfaceAccess,
            Graphics::Capture::IGraphicsCaptureItemInterop,
        },
    },
    core::{IInspectable, Interface},
};

use super::{Agile, Report, clock::Clock, pipeline::Pipeline};

const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;
const BUFFERS: i32 = 2;

pub struct Capture {
    session: GraphicsCaptureSession,
    pool: Direct3D11CaptureFramePool,
    _item: GraphicsCaptureItem,
}

impl Capture {
    pub fn start(
        window: Option<isize>,
        device: IDirect3DDevice,
        pipeline: Arc<Mutex<Pipeline>>,
        clock: Clock,
        report: Report,
    ) -> Result<Self> {
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = match window {
            Some(window) => unsafe { interop.CreateForWindow(HWND(window as *mut _)) }?,
            None => unsafe {
                interop
                    .CreateForMonitor(MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY))
            }?,
        };
        let size = item.Size()?;
        pipeline
            .lock()
            .expect("capture pipeline is poisoned")
            .configure(dimensions(size))?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&device, FORMAT, BUFFERS, size)?;
        let session = pool.CreateCaptureSession(&item)?;
        session.SetIsCursorCaptureEnabled(true)?;
        if GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless)
            .and_then(|request| request.join())
            .is_ok()
        {
            let _ = session.SetIsBorderRequired(false);
        }
        let current = Mutex::new(size);
        let device = Agile(device);
        pool.FrameArrived(
            &TypedEventHandler::<Direct3D11CaptureFramePool, IInspectable>::new({
                let report = report.clone();
                move |pool, _| {
                    let pool = pool.ok()?;
                    let result = arrived(pool, device.get(), &current, &pipeline, clock);
                    if let Err(error) = result {
                        report.fail(error);
                    }
                    Ok(())
                }
            }),
        )?;
        item.Closed(
            &TypedEventHandler::<GraphicsCaptureItem, IInspectable>::new(move |_, _| {
                report.finish();
                Ok(())
            }),
        )?;
        session.StartCapture()?;
        Ok(Self {
            session,
            pool,
            _item: item,
        })
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

fn arrived(
    pool: &Direct3D11CaptureFramePool,
    device: &IDirect3DDevice,
    current: &Mutex<SizeInt32>,
    pipeline: &Mutex<Pipeline>,
    clock: Clock,
) -> Result<()> {
    let frame = pool.TryGetNextFrame()?;
    let content = frame.ContentSize()?;
    let mut pipeline = pipeline.lock().expect("capture pipeline is poisoned");
    let mut size = current.lock().expect("capture size is poisoned");
    if content != *size {
        *size = content;
        pool.Recreate(device, FORMAT, BUFFERS, content)?;
        return pipeline.configure(dimensions(content));
    }
    let texture: ID3D11Texture2D = unsafe {
        frame
            .Surface()?
            .cast::<IDirect3DDxgiInterfaceAccess>()?
            .GetInterface()
    }?;
    let pts = clock.since(frame.SystemRelativeTime()?.Duration);
    pipeline.frame(&texture, dimensions(content), pts)
}

fn dimensions(size: SizeInt32) -> (u32, u32) {
    (size.Width.max(1) as u32, size.Height.max(1) as u32)
}
