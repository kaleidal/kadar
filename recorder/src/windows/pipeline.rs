use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use anyhow::{Result, anyhow};
use windows::{
    Win32::Graphics::{
        Direct3D11::{
            D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_BOX, ID3D11Device,
            ID3D11DeviceContext, ID3D11RenderTargetView, ID3D11ShaderResourceView, ID3D11Texture2D,
        },
        Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12},
    },
    core::Interface,
};

use super::gpu::{Gpu, Nv12, Shaders, Thumbnails, texture, views};
use crate::{
    encode::{
        Packet, Quality, mediafoundation,
        nvenc::{self, Device, SLOTS, Surface},
    },
    output::{Output, Thumbnail},
};

enum Backend {
    Nvenc(nvenc::Encoder),
    MediaFoundation {
        encoder: mediafoundation::Encoder,
        convert: Nv12,
    },
}

struct Target {
    size: (u32, u32),
    slots: Vec<ID3D11Texture2D>,
    views: Vec<ID3D11RenderTargetView>,
    backend: Backend,
    thumbnails: Thumbnails,
    last: Option<usize>,
}

pub struct Pipeline {
    gpu: Gpu,
    shaders: Shaders,
    framerate: u32,
    minimum: Option<(u32, u32)>,
    output: Arc<Mutex<Output>>,
    quality: Quality,
    target: Option<Target>,
    next: Duration,
    captured: Duration,
    hooked: bool,
}

pub struct Drawn<'a> {
    pub view: &'a ID3D11ShaderResourceView,
    pub size: (u32, u32),
    pub flip: bool,
    pub linear: bool,
}

enum Source<'a> {
    Copy(&'a ID3D11Texture2D, (u32, u32)),
    Draw(Drawn<'a>),
    Last,
}

unsafe impl Send for Pipeline {}

impl Pipeline {
    pub fn new(
        gpu: Gpu,
        framerate: u32,
        output: Arc<Mutex<Output>>,
        quality: Quality,
    ) -> Result<Self> {
        Ok(Self {
            shaders: Shaders::new(&gpu.device)?,
            minimum: nvenc::minimum_size(Device::direct3d(gpu.device.as_raw())).ok(),
            gpu,
            framerate,
            output,
            quality,
            target: None,
            next: Duration::ZERO,
            captured: Duration::ZERO,
            hooked: false,
        })
    }

    pub fn device(&self) -> &ID3D11Device {
        &self.gpu.device
    }

    pub fn context(&self) -> &ID3D11DeviceContext {
        &self.gpu.context
    }

    /// Window capture stands aside while the game is captured from inside.
    pub fn set_hooked(&mut self, hooked: bool) {
        self.hooked = hooked;
    }

    fn configure(&mut self, content: (u32, u32)) -> Result<()> {
        let size = ((content.0 & !1).max(2), (content.1 & !1).max(2));
        if self
            .target
            .as_ref()
            .is_some_and(|target| target.size == size)
        {
            return Ok(());
        }
        self.target = None;
        if self
            .minimum
            .is_some_and(|minimum| size.0 < minimum.0 || size.1 < minimum.1)
        {
            return Ok(());
        }
        let device = &self.gpu.device;
        let slots = (0..SLOTS)
            .map(|_| {
                texture(
                    device,
                    size,
                    DXGI_FORMAT_B8G8R8A8_UNORM,
                    D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE,
                )
            })
            .collect::<Result<Vec<_>>>()?;
        let views = slots
            .iter()
            .map(|slot| views::target(device, slot, None))
            .collect::<Result<Vec<_>>>()?;
        let backend = self.backend(&slots, size)?;
        let settings = match &backend {
            Backend::Nvenc(encoder) => encoder.settings(),
            Backend::MediaFoundation { encoder, .. } => encoder.settings(),
        };
        self.output
            .lock()
            .expect("the output is poisoned")
            .restart(settings);
        self.target = Some(Target {
            size,
            thumbnails: Thumbnails::new(device, &slots, size)?,
            slots,
            views,
            backend,
            last: None,
        });
        Ok(())
    }

    fn backend(&self, slots: &[ID3D11Texture2D], size: (u32, u32)) -> Result<Backend> {
        let surfaces: Vec<_> = slots
            .iter()
            .map(|slot| Surface {
                pointer: slot.as_raw() as u64,
                pitch: 0,
            })
            .collect();
        let nvenc = nvenc::Encoder::new(
            Device::direct3d(self.gpu.device.as_raw()),
            &surfaces,
            size,
            self.framerate,
            self.quality,
            self.sink(),
        );
        let failure = match nvenc {
            Ok(encoder) => return Ok(Backend::Nvenc(encoder)),
            Err(error) => error,
        };
        let device = &self.gpu.device;
        let frames = (0..slots.len())
            .map(|_| texture(device, size, DXGI_FORMAT_NV12, D3D11_BIND_RENDER_TARGET))
            .collect::<Result<Vec<_>>>()?;
        let convert = Nv12::new(device, slots, &frames, size)?;
        let encoder = mediafoundation::Encoder::new(
            device,
            &frames,
            size,
            self.framerate,
            self.quality,
            self.sink(),
        )
        .map_err(|error| anyhow!("{failure:#}, and {error:#}"))?;
        Ok(Backend::MediaFoundation { encoder, convert })
    }

    fn sink(&self) -> impl FnMut(Packet) + Send + 'static {
        let output = self.output.clone();
        move |packet| {
            output
                .lock()
                .expect("the output is poisoned")
                .push_frame(packet);
        }
    }

    pub fn frame(
        &mut self,
        source: &ID3D11Texture2D,
        content: (u32, u32),
        pts: Duration,
    ) -> Result<()> {
        if self.hooked {
            return Ok(());
        }
        self.configure(content)?;
        self.captured = pts;
        self.submit(Source::Copy(source, content), pts)
    }

    pub fn game_frame(&mut self, drawn: Drawn, pts: Duration) -> Result<()> {
        self.configure(drawn.size)?;
        self.captured = pts;
        self.submit(Source::Draw(drawn), pts)
    }

    /// Encodes the last frame again once capture has sent nothing for a
    /// frame and a half, as it does while the picture stands still, so the
    /// video keeps time with the sound.
    pub fn repeat(&mut self, now: Duration) -> Result<()> {
        if now < self.captured + self.interval() * 3 / 2 {
            return Ok(());
        }
        self.submit(Source::Last, now)
    }

    /// Whether no frame has come from the game for `still`.
    pub fn starved(&self, now: Duration, still: Duration) -> bool {
        now > self.captured + still
    }

    fn interval(&self) -> Duration {
        Duration::from_secs(1) / self.framerate
    }

    fn submit(&mut self, source: Source, pts: Duration) -> Result<()> {
        if pts < self.next {
            return Ok(());
        }
        let interval = self.interval();
        let Some(target) = self.target.as_mut() else {
            return Ok(());
        };
        let last = target.last;
        if matches!(source, Source::Last) && last.is_none() {
            return Ok(());
        }
        let slot = match &mut target.backend {
            Backend::Nvenc(encoder) => encoder.acquire()?,
            Backend::MediaFoundation { encoder, .. } => encoder.acquire(),
        };
        let Some(slot) = slot else {
            return Ok(());
        };
        self.next = (self.next + interval).max(pts + interval / 2);
        let context = &self.gpu.context;
        let destination = &target.slots[slot];
        match source {
            Source::Copy(texture, content) => {
                let region = D3D11_BOX {
                    left: 0,
                    top: 0,
                    front: 0,
                    right: content.0.min(target.size.0),
                    bottom: content.1.min(target.size.1),
                    back: 1,
                };
                unsafe {
                    context.CopySubresourceRegion(
                        destination,
                        0,
                        0,
                        0,
                        0,
                        texture,
                        0,
                        Some(&region),
                    );
                }
            }
            Source::Draw(drawn) => self.shaders.draw(
                context,
                self.shaders.game(drawn.flip, drawn.linear),
                drawn.view,
                &target.views[slot],
                target.size,
            ),
            Source::Last => {
                if let Some(last) = last.filter(|last| *last != slot) {
                    unsafe { context.CopyResource(destination, &target.slots[last]) };
                }
            }
        }
        target.last = Some(slot);
        match &mut target.backend {
            Backend::Nvenc(encoder) => encoder.encode(slot, pts),
            Backend::MediaFoundation { encoder, convert } => {
                convert.convert(context, &self.shaders, slot);
                encoder.encode(slot, pts)
            }
        }
    }

    pub fn thumbnail(&self) -> Result<Option<Thumbnail>> {
        let Some(target) = &self.target else {
            return Ok(None);
        };
        target
            .last
            .map(|slot| {
                target
                    .thumbnails
                    .capture(&self.gpu.context, &self.shaders, slot)
            })
            .transpose()
    }
}
