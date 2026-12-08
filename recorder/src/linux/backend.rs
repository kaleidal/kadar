use std::{path::Path, sync::Arc, time::Duration};

use anyhow::{Result, anyhow};

use super::gpu::{Blit, Buffer, Cuda, Egl, Nv12, Planes, Texture};
use crate::encode::{
    Packet, Quality, Settings,
    nvenc::{self, Device, SLOTS, Surface},
    vaapi,
};

const BYTES_PER_PIXEL: usize = 4;

pub struct NvencStream {
    texture: Texture,
    buffers: Vec<Buffer>,
    encoder: nvenc::Encoder,
}

pub struct VaapiStream {
    planes: Vec<Planes>,
    encoder: vaapi::Encoder,
}

/// The hardware encoder of the GPU the frames are captured on.
pub enum Backend {
    Nvenc {
        cuda: Cuda,
        stream: Option<NvencStream>,
    },
    Vaapi {
        device: Arc<vaapi::Device>,
        convert: Nv12,
        stream: Option<VaapiStream>,
    },
}

impl Backend {
    /// Prefers NVENC and falls back to VA-API, returning the smallest frame the encoder takes.
    pub fn open(egl: &Egl, node: &Path) -> Result<(Self, (u32, u32))> {
        let nvenc = Cuda::for_current_gl_context().and_then(|cuda| {
            let minimum = nvenc::minimum_size(Device::cuda(cuda.context))?;
            Ok((Self::Nvenc { cuda, stream: None }, minimum))
        });
        let failure = match nvenc {
            Ok(opened) => return Ok(opened),
            Err(error) => error,
        };
        let device =
            vaapi::Device::open(node).map_err(|error| anyhow!("{failure:#}, and {error:#}"))?;
        let minimum = device.minimum_size();
        let backend = Self::Vaapi {
            device: Arc::new(device),
            convert: Nv12::new(&egl.gl)?,
            stream: None,
        };
        Ok((backend, minimum))
    }

    /// Whether every frame goes through the blit, leaving it ready for thumbnails.
    pub fn blits(&self) -> bool {
        matches!(self, Self::Nvenc { .. })
    }

    pub fn start(
        &mut self,
        egl: &Egl,
        blit: &Blit,
        size: (u32, u32),
        framerate: u32,
        quality: Quality,
        sink: impl FnMut(Packet) + Send + 'static,
    ) -> Result<Settings> {
        match self {
            Self::Nvenc { cuda, stream } => {
                let texture = cuda.register(blit.target)?;
                let row = size.0 as usize * BYTES_PER_PIXEL;
                let buffers = (0..SLOTS)
                    .map(|_| cuda.allocate(row, size.1 as usize))
                    .collect::<Result<Vec<_>>>()?;
                let surfaces: Vec<_> = buffers
                    .iter()
                    .map(|buffer| Surface {
                        pointer: buffer.pointer,
                        pitch: buffer.pitch as u32,
                    })
                    .collect();
                let encoder = nvenc::Encoder::new(
                    Device::cuda(cuda.context),
                    &surfaces,
                    size,
                    framerate,
                    quality,
                    sink,
                )?;
                let settings = encoder.settings();
                *stream = Some(NvencStream {
                    texture,
                    buffers,
                    encoder,
                });
                Ok(settings)
            }
            Self::Vaapi { device, stream, .. } => {
                let encoder = vaapi::Encoder::new(device.clone(), size, framerate, quality, sink)?;
                let mut planes = Vec::with_capacity(vaapi::SLOTS);
                for slot in 0..vaapi::SLOTS {
                    match encoder
                        .export(slot)
                        .and_then(|exported| Nv12::import(egl, &exported))
                    {
                        Ok(imported) => planes.push(imported),
                        Err(error) => {
                            planes
                                .into_iter()
                                .for_each(|imported| Nv12::release(egl, imported));
                            return Err(error);
                        }
                    }
                }
                let settings = encoder.settings();
                *stream = Some(VaapiStream { planes, encoder });
                Ok(settings)
            }
        }
    }

    pub fn acquire(&mut self) -> Result<Option<usize>> {
        match self {
            Self::Nvenc {
                stream: Some(stream),
                ..
            } => stream.encoder.acquire(),
            Self::Vaapi {
                stream: Some(stream),
                ..
            } => Ok(stream.encoder.acquire()),
            _ => Ok(None),
        }
    }

    pub fn encode(
        &mut self,
        egl: &Egl,
        blit: &Blit,
        frame: glow::Texture,
        slot: usize,
        pts: Duration,
    ) -> Result<()> {
        match self {
            Self::Nvenc {
                cuda,
                stream: Some(stream),
            } => {
                blit.draw(&egl.gl, frame);
                let row = blit.width as usize * BYTES_PER_PIXEL;
                cuda.copy(
                    &mut stream.texture,
                    &stream.buffers[slot],
                    row,
                    blit.height as usize,
                )?;
                stream.encoder.encode(slot, pts)
            }
            Self::Vaapi {
                convert,
                stream: Some(stream),
                ..
            } => {
                convert.draw(&egl.gl, frame, &stream.planes[slot]);
                stream.encoder.encode(slot, pts)
            }
            _ => Ok(()),
        }
    }

    pub fn stop(&mut self, egl: &Egl) {
        match self {
            Self::Nvenc { cuda, stream } => {
                if let Some(stream) = stream.take() {
                    drop(stream.encoder);
                    for buffer in stream.buffers {
                        cuda.free(buffer);
                    }
                    cuda.unregister(stream.texture);
                }
            }
            Self::Vaapi { stream, .. } => {
                if let Some(stream) = stream.take() {
                    for planes in stream.planes {
                        Nv12::release(egl, planes);
                    }
                }
            }
        }
    }

    pub fn destroy(&mut self, egl: &Egl) {
        self.stop(egl);
        if let Self::Vaapi { convert, .. } = self {
            convert.destroy(&egl.gl);
        }
    }
}
