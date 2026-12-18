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
    stream: Option<Stream>,
    item: GraphicsCaptureItem,
    device: Agile<IDirect3DDevice>,
    pub pipeline: Arc<Mutex<Pipeline>>,
    pub clock: Clock,
    pub report: Report,
    borderless: bool,
}

struct Stream {
    session: GraphicsCaptureSession,
    pool: Direct3D11CaptureFramePool,
    active: Arc<Mutex<Option<SizeInt32>>>,
}

impl Capture {
    pub fn new(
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
        let closed = report.clone();
        item.Closed(
            &TypedEventHandler::<GraphicsCaptureItem, IInspectable>::new(move |_, _| {
                closed.finish();
                Ok(())
            }),
        )?;
        let borderless =
            GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless)
                .and_then(|request| request.join())
                .is_ok();
        Ok(Self {
            stream: None,
            item,
            device: Agile(device),
            pipeline,
            clock,
            report,
            borderless,
        })
    }

    pub fn enable(&mut self, enabled: bool) -> Result<()> {
        if !enabled {
            self.stream = None;
        } else if self.stream.is_none() {
            self.stream = Some(self.open()?);
        }
        Ok(())
    }

    fn open(&self) -> Result<Stream> {
        let size = self.item.Size()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            self.device.get(),
            FORMAT,
            BUFFERS,
            size,
        )?;
        let session = pool.CreateCaptureSession(&self.item)?;
        session.SetIsCursorCaptureEnabled(true)?;
        if self.borderless {
            let _ = session.SetIsBorderRequired(false);
        }
        let active = Arc::new(Mutex::new(Some(size)));

        let device = Agile(self.device.get().clone());
        pool.FrameArrived(
            &TypedEventHandler::<Direct3D11CaptureFramePool, IInspectable>::new({
                let report = self.report.clone();
                let pipeline = self.pipeline.clone();
                let clock = self.clock;
                let active = active.clone();
                move |pool, _| {
                    let mut running = active.lock().expect("capture state is poisoned");
                    let Some(current) = running.as_mut() else {
                        return Ok(());
                    };
                    let pool = pool.ok()?;
                    let result = arrived(pool, device.get(), current, &pipeline, clock);
                    if let Err(error) = result {
                        report.fail(error);
                    }
                    Ok(())
                }
            }),
        )?;
        session.StartCapture()?;
        Ok(Stream {
            session,
            pool,
            active,
        })
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        *self.active.lock().expect("capture state is poisoned") = None;
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

fn arrived(
    pool: &Direct3D11CaptureFramePool,
    device: &IDirect3DDevice,
    size: &mut SizeInt32,
    pipeline: &Mutex<Pipeline>,
    clock: Clock,
) -> Result<()> {
    let frame = pool.TryGetNextFrame()?;
    let content = frame.ContentSize()?;
    if content != *size {
        *size = content;
        return Ok(pool.Recreate(device, FORMAT, BUFFERS, content)?);
    }
    let texture: ID3D11Texture2D = unsafe {
        frame
            .Surface()?
            .cast::<IDirect3DDxgiInterfaceAccess>()?
            .GetInterface()
    }?;
    let pts = clock.since(frame.SystemRelativeTime()?.duration);
    let mut pipeline = pipeline.lock().expect("capture pipeline is poisoned");
    pipeline.frame(&texture, dimensions(content), pts)
}

fn dimensions(size: SizeInt32) -> (u32, u32) {
    (size.Width.max(1) as u32, size.Height.max(1) as u32)
}
