mod api;
mod guid;
mod session;
#[rustfmt::skip]
mod sys;

use std::{
    ffi::c_void,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread::JoinHandle,
    time::Duration,
};

use anyhow::Result;

use super::{Packet, Settings};
use api::{Api, call, extended_struct_version, struct_version};
use session::Session;

pub const SLOTS: usize = 4;

pub struct Surface {
    pub pointer: u64,
    pub pitch: u32,
}

struct Slot {
    registered: sys::NV_ENC_REGISTERED_PTR,
    bitstream: sys::NV_ENC_OUTPUT_PTR,
    mapped: sys::NV_ENC_INPUT_PTR,
}

pub struct Encoder {
    session: Arc<Session>,
    settings: Settings,
    pitch: u32,
    slots: Vec<Slot>,
    free: Vec<usize>,
    finished: Receiver<usize>,
    encoded: Option<Sender<usize>>,
    output: Option<JoinHandle<()>>,
}

impl Encoder {
    pub fn cuda(
        context: *mut c_void,
        surfaces: &[Surface],
        settings: Settings,
        sink: impl FnMut(Packet) + Send + 'static,
    ) -> Result<Self> {
        let session = Arc::new(Session::open(Api::load()?, context, &settings)?);
        let slots = surfaces
            .iter()
            .map(|surface| session.slot(surface, &settings))
            .collect::<Result<Vec<_>>>()?;
        let (encoded, pending) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let bitstreams = slots.iter().map(|slot| slot.bitstream as usize).collect();
        let output = std::thread::Builder::new()
            .name("kadar-nvenc".into())
            .spawn({
                let session = session.clone();
                move || drain(&session, bitstreams, pending, done, sink)
            })?;
        Ok(Self {
            session,
            settings,
            pitch: surfaces[0].pitch,
            free: (0..slots.len()).collect(),
            slots,
            finished,
            encoded: Some(encoded),
            output: Some(output),
        })
    }

    pub fn acquire(&mut self) -> Result<Option<usize>> {
        while let Ok(index) = self.finished.try_recv() {
            self.release(index)?;
        }
        Ok(self.free.pop())
    }

    pub fn encode(&mut self, index: usize, pts: Duration) -> Result<()> {
        let slot = &mut self.slots[index];
        let mut map = sys::NV_ENC_MAP_INPUT_RESOURCE {
            version: struct_version(4),
            registeredResource: slot.registered,
            ..unsafe { std::mem::zeroed() }
        };
        call!(
            self.session.api,
            nvEncMapInputResource(self.session.handle, &mut map)
        )?;
        slot.mapped = map.mappedResource;
        let mut picture = sys::NV_ENC_PIC_PARAMS {
            version: extended_struct_version(7),
            inputWidth: self.settings.width,
            inputHeight: self.settings.height,
            inputPitch: self.pitch,
            inputTimeStamp: pts.as_nanos() as u64,
            inputBuffer: slot.mapped,
            outputBitstream: slot.bitstream,
            bufferFmt: session::INPUT_FORMAT,
            pictureStruct: sys::NV_ENC_PIC_STRUCT_FRAME,
            ..unsafe { std::mem::zeroed() }
        };
        call!(
            self.session.api,
            nvEncEncodePicture(self.session.handle, &mut picture)
        )?;
        self.encoded
            .as_ref()
            .expect("encoder is running")
            .send(index)?;
        Ok(())
    }

    fn release(&mut self, index: usize) -> Result<()> {
        let slot = &mut self.slots[index];
        call!(
            self.session.api,
            nvEncUnmapInputResource(self.session.handle, slot.mapped)
        )?;
        slot.mapped = std::ptr::null_mut();
        self.free.push(index);
        Ok(())
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.encoded = None;
        if let Some(output) = self.output.take() {
            output.join().expect("NVENC output thread panicked");
        }
        for slot in &self.slots {
            if !slot.mapped.is_null() {
                let _ = call!(
                    self.session.api,
                    nvEncUnmapInputResource(self.session.handle, slot.mapped)
                );
            }
            let _ = call!(
                self.session.api,
                nvEncUnregisterResource(self.session.handle, slot.registered)
            );
            let _ = call!(
                self.session.api,
                nvEncDestroyBitstreamBuffer(self.session.handle, slot.bitstream)
            );
        }
    }
}

fn drain(
    session: &Session,
    bitstreams: Vec<usize>,
    pending: Receiver<usize>,
    done: Sender<usize>,
    mut sink: impl FnMut(Packet),
) {
    for index in pending {
        match session.read(bitstreams[index] as sys::NV_ENC_OUTPUT_PTR) {
            Ok(packet) => sink(packet),
            Err(error) => eprintln!("Couldn't read an encoded frame: {error:#}"),
        }
        if done.send(index).is_err() {
            return;
        }
    }
}
