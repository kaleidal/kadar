use std::{
    collections::{HashMap, hash_map::Entry},
    os::fd::RawFd,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use anyhow::{Result, bail};

use super::{
    backend::Backend,
    gpu::{self, Blit, Dmabuf, Egl, Gbm, Image},
};
use crate::{
    encode::Quality,
    output::{Output, Thumbnail},
};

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
    blit: Blit,
}

pub struct Pipeline {
    egl: Egl,
    backend: Backend,
    framerate: u32,
    minimum: (u32, u32),
    output: Arc<Mutex<Output>>,
    quality: Quality,
    target: Option<Target>,
    images: HashMap<usize, Image>,
    last: Option<usize>,
    captured: Duration,
    epoch: Instant,
}

impl Pipeline {
    pub fn new(
        framerate: u32,
        output: Arc<Mutex<Output>>,
        quality: Quality,
        epoch: Instant,
    ) -> Result<Self> {
        let (egl, backend, minimum) = open()?;
        Ok(Self {
            egl,
            backend,
            framerate,
            minimum,
            output,
            quality,
            target: None,
            images: HashMap::new(),
            last: None,
            captured: Duration::ZERO,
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
        let output = self.output.clone();
        let settings = self.backend.start(
            &self.egl,
            &blit,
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
            .restart(settings);
        self.target = Some(Target { format, blit });
        Ok(())
    }

    pub fn forget(&mut self, buffer: usize) {
        if let Some(image) = self.images.remove(&buffer) {
            self.egl.release(image);
        }
        if self.last == Some(buffer) {
            self.last = None;
        }
    }

    pub fn frame(&mut self, buffer: usize, plane: Plane) -> Result<()> {
        let Some(target) = self.target.as_ref() else {
            return Ok(());
        };
        let Some(slot) = self.backend.acquire()? else {
            return Ok(());
        };
        let image = match self.images.entry(buffer) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(self.egl.import(&Dmabuf {
                fd: plane.fd,
                offset: plane.offset,
                stride: plane.stride,
                width: target.format.width,
                height: target.format.height,
                fourcc: target.format.fourcc,
                modifier: target.format.modifier,
            })?),
        };
        self.last = Some(buffer);
        self.captured = self.epoch.elapsed();
        self.backend
            .encode(&self.egl, &target.blit, image.texture, slot, self.captured)
    }

    /// Encodes the last frame again once the desktop has sent nothing for
    /// a frame and a half, as it does while the picture stands still, so
    /// the video keeps time with the sound.
    pub fn repeat(&mut self) -> Result<()> {
        let now = self.epoch.elapsed();
        if now < self.captured + self.interval() * 3 / 2 {
            return Ok(());
        }
        let (Some(target), Some(image)) = (
            &self.target,
            self.last.and_then(|buffer| self.images.get(&buffer)),
        ) else {
            return Ok(());
        };
        let Some(slot) = self.backend.acquire()? else {
            return Ok(());
        };
        self.backend
            .encode(&self.egl, &target.blit, image.texture, slot, now)
    }

    pub fn interval(&self) -> Duration {
        Duration::from_secs(1) / self.framerate
    }

    pub fn thumbnail(&self) -> Result<Option<Thumbnail>> {
        let Some(target) = &self.target else {
            return Ok(None);
        };
        if !self.backend.blits() {
            let Some(image) = self.last.and_then(|buffer| self.images.get(&buffer)) else {
                return Ok(None);
            };
            target.blit.draw(&self.egl.gl, image.texture);
        }
        gpu::thumbnail(&self.egl.gl, &target.blit, THUMBNAIL_WIDTH).map(Some)
    }

    fn reset(&mut self) {
        for (_, image) in self.images.drain() {
            self.egl.release(image);
        }
        self.last = None;
        self.backend.stop(&self.egl);
        if let Some(target) = self.target.take() {
            target.blit.destroy(&self.egl.gl);
        }
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        self.reset();
        self.backend.destroy(&self.egl);
    }
}

fn open() -> Result<(Egl, Backend, (u32, u32))> {
    let mut failures = Vec::new();
    for node in gpu::render_nodes()? {
        let opened = Egl::open(&node).and_then(|egl| {
            let (backend, minimum) = Backend::open(&egl, &node)?;
            Ok((egl, backend, minimum))
        });
        match opened {
            Ok(opened) => return Ok(opened),
            Err(error) => failures.push(format!("{}: {error:#}", node.display())),
        }
    }
    bail!("no GPU can record ({})", failures.join("; "))
}
