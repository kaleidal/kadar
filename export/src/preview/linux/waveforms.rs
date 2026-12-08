use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use anyhow::{Context, Result, ensure};
use gstreamer::{self as gst, prelude::*};
use gstreamer_app::{AppSink, AppSinkCallbacks};

use super::{Pipeline, chain, element, time};
use crate::preview::peaks::Peaks;

const RATE: u32 = 48_000;

type Tracks = Arc<Mutex<Vec<(usize, Arc<Mutex<Peaks>>)>>>;

pub fn waveforms(source: &Path, per_second: u32) -> Result<Vec<Vec<u8>>> {
    let (pipeline, demux) = Pipeline::open(source)?;
    let tracks = Tracks::default();
    let found = tracks.clone();
    let weak = pipeline.0.downgrade();
    demux.connect_pad_added(move |demux, pad| {
        let name = pad.name();
        let Some(("audio", index)) = name.split_once('_') else {
            pad.add_probe(gst::PadProbeType::BUFFER, |_, _| gst::PadProbeReturn::Drop);
            return;
        };
        let linked = weak
            .upgrade()
            .context("the preview ended")
            .and_then(|pipeline| {
                let peaks = attach(&pipeline, pad, per_second)?;
                found
                    .lock()
                    .expect("tracks lock")
                    .push((index.parse()?, peaks));
                Ok(())
            });
        if let Err(error) = linked {
            gst::element_error!(demux, gst::StreamError::Failed, ["{error:#}"]);
        }
    });

    pipeline.preroll()?;
    if tracks.lock().expect("tracks lock").is_empty() {
        return Ok(Vec::new());
    }
    let duration = pipeline.duration()?;
    let seek = gst::event::Seek::builder(
        1.0,
        gst::SeekFlags::FLUSH | gst::SeekFlags::TRICKMODE | gst::SeekFlags::TRICKMODE_KEY_UNITS,
        gst::SeekType::Set,
        gst::ClockTime::ZERO,
        gst::SeekType::None,
        gst::ClockTime::NONE,
    )
    .trickmode_interval(time(duration))
    .build();
    ensure!(pipeline.0.send_event(seek), "couldn't skip the video");
    pipeline.0.set_state(gst::State::Playing)?;
    pipeline.wait(gst::MessageType::Eos)?;

    let mut tracks = std::mem::take(&mut *tracks.lock().expect("tracks lock"));
    tracks.sort_by_key(|(index, _)| *index);
    Ok(tracks
        .into_iter()
        .map(|(_, peaks)| peaks.lock().expect("peaks lock").finish(duration))
        .collect())
}

fn attach(pipeline: &gst::Pipeline, pad: &gst::Pad, per_second: u32) -> Result<Arc<Mutex<Peaks>>> {
    let peaks = Arc::new(Mutex::new(Peaks::new(per_second)));
    let filled = peaks.clone();
    let sink = AppSink::builder()
        .sync(false)
        .caps(
            &gst::Caps::builder("audio/x-raw")
                .field("format", "S16LE")
                .field("rate", RATE as i32)
                .build(),
        )
        .callbacks(
            AppSinkCallbacks::builder()
                .new_sample(move |sink| {
                    let sample = sink.pull_sample().map_err(|_| gst::FlowError::Eos)?;
                    let channels = sample
                        .caps()
                        .and_then(|caps| caps.structure(0)?.get::<i32>("channels").ok())
                        .ok_or(gst::FlowError::NotNegotiated)?;
                    let buffer = sample.buffer().ok_or(gst::FlowError::Error)?;
                    let at = buffer.pts().ok_or(gst::FlowError::Error)?;
                    let map = buffer.map_readable().map_err(|_| gst::FlowError::Error)?;
                    let (_, samples, _) = unsafe { map.as_slice().align_to::<i16>() };
                    filled.lock().expect("peaks lock").add(
                        at.into(),
                        RATE,
                        channels as usize,
                        samples,
                    );
                    Ok(gst::FlowSuccess::Ok)
                })
                .build(),
        )
        .build();
    let queue = element("queue").build()?;
    let decode = element("decodebin").build()?;
    let convert = element("audioconvert").build()?;
    chain(pipeline, &[queue.clone(), decode.clone()])?;
    chain(
        pipeline,
        &[
            convert.clone(),
            element("audioresample").build()?,
            sink.upcast(),
        ],
    )?;
    let decoded = convert.static_pad("sink").expect("converters have a sink");
    decode.connect_pad_added(move |_, pad| {
        let _ = pad.link(&decoded);
    });
    pad.link(&queue.static_pad("sink").expect("queues have a sink"))?;
    Ok(peaks)
}
