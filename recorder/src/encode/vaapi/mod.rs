mod bits;
mod device;
mod h264;
mod hevc;
mod level;
mod picture;
mod rate;
mod sys;

use std::{
    os::fd::{FromRawFd, OwnedFd, RawFd},
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread::JoinHandle,
    time::Duration,
};

use anyhow::{Result, bail};

use super::{Codec, Packet, Quality, Settings};
use h264::H264;
use hevc::Hevc;
use picture::{Batch, Frame, Geometry, Syntax};
use rate::Rate;
use sys::{Id, call};

pub use device::Device;

pub const SLOTS: usize = 4;

/// One plane of an exported NV12 frame, borrowing its file descriptor from [`Exported`].
pub struct Plane {
    pub fd: RawFd,
    pub fourcc: u32,
    pub offset: u32,
    pub pitch: u32,
    pub modifier: u64,
    pub width: u32,
    pub height: u32,
}

/// The luma and chroma planes of an encoder input, writable from other APIs.
pub struct Exported {
    pub planes: [Plane; 2],
    _objects: Vec<OwnedFd>,
}

struct Job {
    index: usize,
    pts: Duration,
    keyframe: bool,
}

struct Slot {
    surface: Id,
    coded: Id,
    recon: usize,
}

struct Resources {
    device: Arc<Device>,
    surfaces: Vec<Id>,
    context: Id,
    coded: Vec<Id>,
}

impl Drop for Resources {
    fn drop(&mut self) {
        let display = &self.device.display;
        for buffer in &self.coded {
            let _ = call!(display.api, vaDestroyBuffer(display.raw, *buffer));
        }
        if self.context != sys::INVALID_ID {
            let _ = call!(display.api, vaDestroyContext(display.raw, self.context));
        }
        if !self.surfaces.is_empty() {
            let _ = call!(
                display.api,
                vaDestroySurfaces(
                    display.raw,
                    self.surfaces.as_mut_ptr(),
                    self.surfaces.len() as i32
                )
            );
        }
    }
}

pub struct Encoder {
    resources: Resources,
    settings: Settings,
    geometry: Geometry,
    syntax: Box<dyn Syntax>,
    rate: Rate,
    slots: Vec<Slot>,
    recon: Vec<Id>,
    reference: Option<usize>,
    count: u64,
    idr_id: u16,
    free: Vec<usize>,
    finished: Receiver<usize>,
    encoded: Option<Sender<Job>>,
    output: Option<JoinHandle<()>>,
}

impl Encoder {
    pub fn new(
        device: Arc<Device>,
        size: (u32, u32),
        framerate: u32,
        quality: Quality,
        sink: impl FnMut(Packet) + Send + 'static,
    ) -> Result<Self> {
        let capabilities = device.capabilities;
        let settings = Settings::new(capabilities.codec, size.0, size.1, framerate, quality);
        let geometry = Geometry::new(size.0, size.1, capabilities.alignment);
        let rate = Rate::new(capabilities.rate_control, settings.bitrate, framerate);
        let syntax: Box<dyn Syntax> = match capabilities.codec {
            Codec::H264 => Box::new(H264::new(geometry, framerate, framerate, rate.peak())),
            Codec::Hevc => Box::new(Hevc::new(
                geometry,
                capabilities.tools,
                framerate,
                framerate,
                rate.peak(),
                capabilities.gpb,
            )),
        };
        let mut resources = Resources {
            device,
            surfaces: Vec::new(),
            context: sys::INVALID_ID,
            coded: Vec::new(),
        };
        resources.surfaces = create_surfaces(&resources.device, geometry.padded, 2 * SLOTS + 1)?;
        let display = &resources.device.display;
        call!(
            display.api,
            vaCreateContext(
                display.raw,
                resources.device.config,
                geometry.padded.0 as i32,
                geometry.padded.1 as i32,
                sys::PROGRESSIVE,
                resources.surfaces.as_mut_ptr(),
                resources.surfaces.len() as i32,
                &mut resources.context
            )
        )?;
        let coded_size = 3 * geometry.padded.0 * geometry.padded.1 + (1 << 16);
        for _ in 0..SLOTS {
            let mut buffer = sys::INVALID_ID;
            call!(
                display.api,
                vaCreateBuffer(
                    display.raw,
                    resources.context,
                    sys::BUFFER_CODED,
                    coded_size,
                    1,
                    std::ptr::null_mut(),
                    &mut buffer
                )
            )?;
            resources.coded.push(buffer);
        }
        let slots: Vec<Slot> = (0..SLOTS)
            .map(|index| Slot {
                surface: resources.surfaces[index],
                coded: resources.coded[index],
                recon: 0,
            })
            .collect();
        let recon = resources.surfaces[SLOTS..].to_vec();
        let (encoded, pending) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let output = std::thread::Builder::new()
            .name("kadar-vaapi".into())
            .spawn({
                let device = resources.device.clone();
                let buffers = slots
                    .iter()
                    .map(|slot| (slot.surface, slot.coded))
                    .collect();
                move || drain(&device, buffers, pending, done, sink)
            })?;
        Ok(Self {
            resources,
            settings,
            geometry,
            syntax,
            rate,
            free: (0..slots.len()).collect(),
            slots,
            recon,
            reference: None,
            count: 0,
            idr_id: 0,
            finished,
            encoded: Some(encoded),
            output: Some(output),
        })
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    pub fn export(&self, index: usize) -> Result<Exported> {
        let display = &self.resources.device.display;
        let mut descriptor = sys::PrimeDescriptor::default();
        call!(
            display.api,
            vaExportSurfaceHandle(
                display.raw,
                self.slots[index].surface,
                sys::MEMORY_DRM_PRIME_2,
                sys::EXPORT_WRITE_ONLY | sys::EXPORT_SEPARATE_LAYERS,
                std::ptr::from_mut(&mut descriptor).cast()
            )
        )?;
        let objects = descriptor.objects[..descriptor.num_objects as usize]
            .iter()
            .map(|object| unsafe { OwnedFd::from_raw_fd(object.fd) })
            .collect();
        if descriptor.num_layers != 2 {
            bail!(
                "the GPU shared an NV12 frame as {} layers",
                descriptor.num_layers
            );
        }
        let (width, height) = self.geometry.padded;
        let plane = |layer: &sys::PrimeLayer, width, height| {
            let object = &descriptor.objects[layer.object_index[0] as usize];
            Plane {
                fd: object.fd,
                fourcc: layer.drm_format,
                offset: layer.offset[0],
                pitch: layer.pitch[0],
                modifier: object.modifier,
                width,
                height,
            }
        };
        Ok(Exported {
            planes: [
                plane(&descriptor.layers[0], width, height),
                plane(&descriptor.layers[1], width / 2, height / 2),
            ],
            _objects: objects,
        })
    }

    pub fn acquire(&mut self) -> Option<usize> {
        self.free.extend(self.finished.try_iter());
        self.free.pop()
    }

    pub fn encode(&mut self, index: usize, pts: Duration) -> Result<()> {
        let order = (self.count % u64::from(self.settings.framerate)) as u32;
        let idr = order == 0;
        if idr && self.count > 0 {
            self.idr_id = self.idr_id.wrapping_add(1);
        }
        let recon = self.unused_recon(index);
        let slot = &self.slots[index];
        let frame = Frame {
            idr,
            order,
            idr_id: self.idr_id,
            recon: self.recon[recon],
            reference: self
                .reference
                .map_or(sys::INVALID_ID, |reference| self.recon[reference]),
            coded: slot.coded,
        };
        let packed = self.resources.device.capabilities.packed;
        let mut batch = Batch::new(&self.resources.device, self.resources.context);
        if idr {
            self.syntax.sequence(&mut batch)?;
            self.rate.submit(&mut batch)?;
            if packed & sys::PACKED_SEQUENCE != 0 {
                batch.packed(sys::PACKED_HEADER_SEQUENCE, &self.syntax.sequence_header())?;
            }
        }
        self.syntax.picture(&mut batch, &frame)?;
        if packed & sys::PACKED_SLICE != 0 {
            batch.packed(sys::PACKED_HEADER_SLICE, &self.syntax.slice_header(&frame))?;
        }
        self.syntax.slice(&mut batch, &frame)?;
        batch.render(slot.surface)?;
        drop(batch);
        self.slots[index].recon = recon;
        self.reference = Some(recon);
        self.count += 1;
        self.encoded
            .as_ref()
            .expect("encoder is running")
            .send(Job {
                index,
                pts,
                keyframe: idr,
            })?;
        Ok(())
    }

    fn unused_recon(&self, index: usize) -> usize {
        let busy: Vec<usize> = (0..self.slots.len())
            .filter(|slot| *slot != index && !self.free.contains(slot))
            .map(|slot| self.slots[slot].recon)
            .chain(self.reference)
            .collect();
        (0..self.recon.len())
            .find(|recon| !busy.contains(recon))
            .expect("there's a spare reconstructed surface for every slot")
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.encoded = None;
        if let Some(output) = self.output.take() {
            output.join().expect("VA-API output thread panicked");
        }
    }
}

fn create_surfaces(device: &Device, size: (u32, u32), count: usize) -> Result<Vec<Id>> {
    let display = &device.display;
    let mut format = sys::SurfaceAttrib {
        kind: sys::SURFACE_PIXEL_FORMAT,
        flags: sys::SURFACE_ATTRIB_SETTABLE,
        value: sys::GenericValue {
            kind: sys::GENERIC_INTEGER,
            value: sys::GenericUnion {
                integer: sys::FOURCC_NV12,
            },
        },
    };
    let mut surfaces = vec![sys::INVALID_ID; count];
    call!(
        display.api,
        vaCreateSurfaces(
            display.raw,
            sys::RT_FORMAT_YUV420,
            size.0,
            size.1,
            surfaces.as_mut_ptr(),
            count as u32,
            &mut format,
            1
        )
    )?;
    Ok(surfaces)
}

fn drain(
    device: &Device,
    buffers: Vec<(Id, Id)>,
    pending: Receiver<Job>,
    done: Sender<usize>,
    mut sink: impl FnMut(Packet),
) {
    for job in pending {
        match read(device, buffers[job.index]) {
            Ok(data) => sink(Packet {
                pts: job.pts,
                data,
                keyframe: job.keyframe,
            }),
            Err(error) => eprintln!("Couldn't read an encoded frame: {error:#}"),
        }
        if done.send(job.index).is_err() {
            return;
        }
    }
}

fn read(device: &Device, (surface, coded): (Id, Id)) -> Result<Arc<[u8]>> {
    let display = &device.display;
    call!(display.api, vaSyncSurface(display.raw, surface))?;
    let mut mapped = std::ptr::null_mut();
    call!(display.api, vaMapBuffer(display.raw, coded, &mut mapped))?;
    let mut data = Vec::new();
    let mut segment = mapped.cast::<sys::CodedSegment>().cast_const();
    while let Some(current) = unsafe { segment.as_ref() } {
        data.extend_from_slice(unsafe {
            std::slice::from_raw_parts(current.buf.cast::<u8>(), current.size as usize)
        });
        segment = current.next.cast();
    }
    call!(display.api, vaUnmapBuffer(display.raw, coded))?;
    Ok(data.into())
}
