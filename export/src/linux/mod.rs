mod audio;
mod gate;
mod retime;
mod video;

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

use anyhow::{Context, Result, anyhow};
use gstreamer::{self as gst, prelude::*};

use crate::{Job, Outcome};
use gate::Gate;

const TICK: gst::ClockTime = gst::ClockTime::from_mseconds(50);

pub fn transcode(job: &Job, cancel: &AtomicBool, mut progress: impl FnMut(f64)) -> Result<Outcome> {
    gst::init()?;
    let pipeline = Pipeline(gst::Pipeline::new());
    let position = Arc::new(AtomicU64::new(0));
    let demux = build(&pipeline.0, job, &position)?;
    let gate = Gate::new(&demux);

    pipeline.0.set_state(gst::State::Playing)?;
    let bus = pipeline.0.bus().expect("pipelines have a bus");
    let mut opened = false;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(Outcome::Cancelled);
        }
        if !opened && gate.reached() {
            gate.open(&demux, &job.edit.bounds())?;
            opened = true;
        }
        if let Some(message) =
            bus.timed_pop_filtered(TICK, &[gst::MessageType::Eos, gst::MessageType::Error])
        {
            return match message.view() {
                gst::MessageView::Error(error) => Err(anyhow!("{}", error.error())),
                _ => Ok(Outcome::Finished),
            };
        }
        progress(job.fraction(Duration::from_nanos(position.load(Ordering::Relaxed))));
    }
}

fn build(pipeline: &gst::Pipeline, job: &Job, position: &Arc<AtomicU64>) -> Result<gst::Element> {
    let source = element("filesrc")
        .property("location", job.source.to_string_lossy().as_ref())
        .build()?;
    let demux = element("qtdemux").build()?;
    let mux = element("mp4mux").property("faststart", true).build()?;
    let streams = element("multiqueue")
        .property("max-size-bytes", 0u32)
        .property("max-size-time", 0u64)
        .build()?;
    let sink = element("filesink")
        .property("location", job.destination.to_string_lossy().as_ref())
        .build()?;
    pipeline.add_many([&source, &demux, &streams, &mux, &sink])?;
    source.link(&demux)?;
    mux.link(&sink)?;

    let edit = Arc::new(job.edit.clone());
    let mixer = (!job.tracks.is_empty())
        .then(|| audio::Mixer::new(pipeline, &mux, &job.tracks, edit.clone()))
        .transpose()?;
    let video = video::Branch {
        pipeline: pipeline.downgrade(),
        mux: mux
            .request_pad_simple("video_%u")
            .context("mp4mux has no video input")?,
        quality: job.quality,
        edit,
        position: position.clone(),
    };
    demux.connect_pad_added(move |demux, pad| {
        let name = pad.name();
        let linked = match (name.split_once('_'), &mixer) {
            (Some(("video", _)), _) => pad
                .current_caps()
                .context("the video has no format")
                .and_then(|caps| queue(&streams, pad, |queued| video.attach(&caps, queued))),
            (Some(("audio", index)), Some(mixer)) => index
                .parse()
                .map_err(anyhow::Error::from)
                .and_then(|index| {
                    if mixer.carries(index) {
                        queue(&streams, pad, |queued| mixer.attach(queued, index))
                    } else {
                        Ok(())
                    }
                }),
            _ => Ok(()),
        };
        if let Err(error) = linked {
            gst::element_error!(demux, gst::StreamError::Failed, ["{error:#}"]);
        }
    });
    Ok(demux)
}

fn queue(
    streams: &gst::Element,
    pad: &gst::Pad,
    attach: impl FnOnce(&gst::Pad) -> Result<()>,
) -> Result<()> {
    let input = streams
        .request_pad_simple("sink_%u")
        .context("multiqueue has no inputs")?;
    let queued = input
        .iterate_internal_links()
        .next()?
        .context("multiqueue has no output for its input")?;
    attach(&queued)?;
    pad.link(&input)?;
    Ok(())
}

fn element(factory: &str) -> gst::element_factory::ElementBuilder<'_> {
    gst::ElementFactory::make(factory)
}

fn chain(pipeline: &gst::Pipeline, elements: &[gst::Element]) -> Result<()> {
    pipeline.add_many(elements)?;
    gst::Element::link_many(elements)?;
    for element in elements {
        element.sync_state_with_parent()?;
    }
    Ok(())
}

fn clock(at: Duration) -> gst::ClockTime {
    gst::ClockTime::from_nseconds(at.as_nanos() as u64)
}

struct Pipeline(gst::Pipeline);

impl Drop for Pipeline {
    fn drop(&mut self) {
        let _ = self.0.set_state(gst::State::Null);
    }
}
