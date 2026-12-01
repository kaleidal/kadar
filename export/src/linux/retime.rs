use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use gstreamer::{self as gst, prelude::*};
use gstreamer_audio as gst_audio;

use super::clock;
use crate::Edit;

pub fn video(pad: &gst::Pad, edit: Arc<Edit>, position: Arc<AtomicU64>) {
    let length = clock(edit.length());
    probe(pad, length, move |_, mut buffer| {
        let start = source(buffer.pts()?);
        let span = start..start + buffer.duration().map(source).unwrap_or_default();
        let (kept, output) = edit.kept(&span)?;
        let frame = buffer.make_mut();
        frame.set_pts(clock(output));
        frame.set_duration(clock(kept.end - kept.start));
        position.store(clock(output).nseconds(), Ordering::Relaxed);
        Some(buffer)
    });
}

pub fn audio(pad: &gst::Pad, edit: Arc<Edit>) {
    let length = clock(edit.length());
    probe(pad, length, move |pad, buffer| {
        let caps = pad.current_caps()?;
        let format = gst_audio::AudioInfo::from_caps(&caps).ok()?;
        let rate = u64::from(format.rate());
        let frames = buffer.size() / format.bpf() as usize;
        let cut = edit.cut(source(buffer.pts()?), frames, format.rate())?;
        let mut kept =
            gst_audio::audio_buffer_truncate(buffer, format.bpf(), cut.skip, Some(cut.frames));
        let start = gst::ClockTime::SECOND.mul_div_ceil(cut.at, rate)?;
        let end = gst::ClockTime::SECOND.mul_div_ceil(cut.at + cut.frames as u64, rate)?;
        let piece = kept.make_mut();
        piece.set_pts(start);
        piece.set_duration(end - start);
        Some(kept)
    });
}

fn probe(
    pad: &gst::Pad,
    length: gst::ClockTime,
    retime: impl Fn(&gst::Pad, gst::Buffer) -> Option<gst::Buffer> + Send + Sync + 'static,
) {
    pad.add_probe(
        gst::PadProbeType::BUFFER | gst::PadProbeType::EVENT_DOWNSTREAM,
        move |pad, info| match info.data.take() {
            Some(gst::PadProbeData::Buffer(buffer)) => match retime(pad, buffer) {
                Some(buffer) => {
                    info.data = Some(gst::PadProbeData::Buffer(buffer));
                    gst::PadProbeReturn::Ok
                }
                None => gst::PadProbeReturn::Drop,
            },
            Some(gst::PadProbeData::Event(event)) => {
                info.data = Some(gst::PadProbeData::Event(restart(event, length)));
                gst::PadProbeReturn::Ok
            }
            data => {
                info.data = data;
                gst::PadProbeReturn::Ok
            }
        },
    );
}

fn restart(event: gst::Event, length: gst::ClockTime) -> gst::Event {
    let gst::EventView::Segment(segment) = event.view() else {
        return event;
    };
    let Some(timed) = segment.segment().downcast_ref::<gst::ClockTime>() else {
        return event;
    };
    let mut output = timed.clone();
    output.set_start(gst::ClockTime::ZERO);
    output.set_time(gst::ClockTime::ZERO);
    output.set_position(gst::ClockTime::ZERO);
    output.set_stop(length);
    gst::event::Segment::builder(&output)
        .seqnum(event.seqnum())
        .build()
}

fn source(at: gst::ClockTime) -> Duration {
    Duration::from_nanos(at.nseconds())
}
