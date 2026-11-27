use std::{
    collections::HashMap,
    os::fd::RawFd,
    sync::{Arc, Mutex},
    time::Instant,
};

use anyhow::Result;

use super::gpu::{self, Blit, Buffer, Cuda, Dmabuf, Egl, Gbm, Image, Texture};
use crate::{
    encode::{
        Quality,
        nvenc::{self, Device, Encoder, SLOTS, Surface},
    },
    output::{Output, Thumbnail},
};

const BYTES_PER_PIXEL: usize = 4;
const THUMBNAIL_WIDTH: i32 = 640;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Format {
    pub width: u32,
    pub height: u32,
    pub fourcc: u32,
    pub modifier: u64,
}

pub struct Plane {
    pub fd: RawFd,
    pub offset: u32,
    pub stride: u32,
}

struct Target {
    format: Format,
    size: (u32, u32),
    blit: Blit,
    texture: Texture,
    buffers: Vec<Buffer>,
    encoder: Encoder,
}

pub struct Pipeline {
    egl: Egl,
    cuda: Cuda,
    framerate: u32,
    minimum: (u32, u32),
    output: Arc<Mutex<Output>>,
    quality: Quality,
    target: Option<Target>,
    images: HashMap<usize, Image>,
    epoch: Instant,
}

impl Pipeline {
    pub fn new(
        framerate: u32,
        output: Arc<Mutex<Output>>,
        quality: Quality,
        epoch: Instant,
    ) -> Result<Self> {
        let egl = Egl::open()?;
        let cuda = Cuda::for_current_gl_context()?;
        let minimum = nvenc::minimum_size(Device::cuda(cuda.context))?;
        Ok(Self {
            egl,
            cuda,
            framerate,
            minimum,
            output,
            quality,
            target: None,
            images: HashMap::new(),
            epoch,
        })
    }

    pub fn modifiers(&self, fourcc: u32) -> Vec<u64> {
        self.egl.modifiers(fourcc)
    }

    pub fn gbm(&self) -> &Gbm {
        &self.egl.gbm
    }

    pub fn configure(&mut self, format: Format) -> Result<()> {
        if self
            .target
            .as_ref()
            .is_some_and(|target| target.format == format)
        {
            return Ok(());
        }
        self.reset();
        let size = (format.width & !1, format.height & !1);
        if size.0 < self.minimum.0 || size.1 < self.minimum.1 {
            return Ok(());
        }
        let blit = Blit::new(&self.egl.gl, size.0, size.1)?;
        let texture = self.cuda.register(blit.target)?;
        let row = size.0 as usize * BYTES_PER_PIXEL;
        let buffers = (0..SLOTS)
            .map(|_| self.cuda.allocate(row, size.1 as usize))
            .collect::<Result<Vec<_>>>()?;
        let surfaces: Vec<_> = buffers
            .iter()
            .map(|buffer| Surface {
                pointer: buffer.pointer,
                pitch: buffer.pitch as u32,
            })
            .collect();
        let output = self.output.clone();
        let encoder = Encoder::new(
            Device::cuda(self.cuda.context),
            &surfaces,
            size,
            self.framerate,
            self.quality,
            move |packet| {
                output
                    .lock()
                    .expect("the output is poisoned")
                    .push_frame(packet);
            },
        )?;
        self.output
            .lock()
            .expect("the output is poisoned")
            .restart(encoder.settings());
        self.target = Some(Target {
            format,
            size,
            blit,
            texture,
            buffers,
            encoder,
        });
        Ok(())
    }

    pub fn forget(&mut self, buffer: usize) {
        if let Some(image) = self.images.remove(&buffer) {
            self.egl.release(image);
        }
    }

    pub fn frame(&mut self, buffer: usize, plane: Plane) -> Result<()> {
        let Some(target) = self.target.as_mut() else {
            return Ok(());
        };
        let Some(slot) = target.encoder.acquire()? else {
            return Ok(());
        };
        let image = match self.images.entry(buffer) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(self.egl.import(&Dmabuf {
                    fd: plane.fd,
                    offset: plane.offset,
                    stride: plane.stride,
                    width: target.format.width,
                    height: target.format.height,
                    fourcc: target.format.fourcc,
                    modifier: target.format.modifier,
                })?)
            }
        };
        target.blit.draw(&self.egl.gl, image.texture);
        let row = target.size.0 as usize * BYTES_PER_PIXEL;
        self.cuda.copy(
            &mut target.texture,
            &target.buffers[slot],
            row,
            target.size.1 as usize,
        )?;
        target.encoder.encode(slot, self.epoch.elapsed())
    }

    pub fn thumbnail(&self) -> Result<Option<Thumbnail>> {
        self.target
            .as_ref()
            .map(|target| gpu::thumbnail(&self.egl.gl, &target.blit, THUMBNAIL_WIDTH))
            .transpose()
    }

    fn reset(&mut self) {
        for (_, image) in self.images.drain() {
            self.egl.release(image);
        }
        if let Some(target) = self.target.take() {
            drop(target.encoder);
            for buffer in target.buffers {
                self.cuda.free(buffer);
            }
            self.cuda.unregister(target.texture);
            target.blit.destroy(&self.egl.gl);
        }
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        self.reset();
    }
}
