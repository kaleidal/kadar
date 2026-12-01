use std::{
    ops::Range,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver},
    },
    time::Duration,
};

use anyhow::{Result, ensure};
use gstreamer::{self as gst, prelude::*};

use super::clock;

pub struct Gate {
    probes: Arc<Mutex<Vec<(gst::Pad, gst::PadProbeId)>>>,
    reached: Receiver<()>,
}

impl Gate {
    pub fn new(demux: &gst::Element) -> Self {
        let probes = Arc::new(Mutex::new(Vec::new()));
        let (reach, reached) = mpsc::channel();
        let held = probes.clone();
        demux.connect_pad_added(move |_, pad| {
            let reach = reach.clone();
            let probe = pad.add_probe(
                gst::PadProbeType::BLOCK | gst::PadProbeType::BUFFER,
                move |_, _| {
                    let _ = reach.send(());
                    gst::PadProbeReturn::Ok
                },
            );
            if let Some(probe) = probe {
                held.lock().expect("probes lock").push((pad.clone(), probe));
            }
        });
        Self { probes, reached }
    }

    pub fn reached(&self) -> bool {
        self.reached.try_recv().is_ok()
    }

    pub fn open(&self, demux: &gst::Element, bounds: &Range<Duration>) -> Result<()> {
        let seek = gst::event::Seek::new(
            1.0,
            gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE,
            gst::SeekType::Set,
            clock(bounds.start),
            gst::SeekType::Set,
            clock(bounds.end),
        );
        ensure!(demux.send_event(seek), "couldn't seek to the edit");
        for (pad, probe) in self.probes.lock().expect("probes lock").drain(..) {
            pad.remove_probe(probe);
        }
        Ok(())
    }
}
