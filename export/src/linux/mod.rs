mod audio;
mod gate;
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
            gate.open(&demux, &job.span)?;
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
    let sink = element("filesink")
        .property("location", job.destination.to_string_lossy().as_ref())
        .build()?;
    pipeline.add_many([&source, &demux, &mux, &sink])?;
    source.link(&demux)?;
    mux.link(&sink)?;

    let mixer = (!job.tracks.is_empty())
        .then(|| audio::Mixer::new(pipeline, &mux, &job.tracks))
        .transpose()?;
    let video = video::Branch {
        pipeline: pipeline.downgrade(),
        mux: mux
            .request_pad_simple("video_%u")
            .context("mp4mux has no video input")?,
        quality: job.quality,
        position: position.clone(),
    };
    demux.connect_pad_added(move |demux, pad| {
        let name = pad.name();
        let linked = match (name.split_once('_'), &mixer) {
            (Some(("video", _)), _) => video.attach(pad),
            (Some(("audio", index)), Some(mixer)) => index
                .parse()
                .map_err(anyhow::Error::from)
                .and_then(|index| mixer.attach(pad, index)),
            _ => Ok(()),
        };
        if let Err(error) = linked {
            gst::element_error!(demux, gst::StreamError::Failed, ["{error:#}"]);
        }
    });
    Ok(demux)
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

struct Pipeline(gst::Pipeline);

impl Drop for Pipeline {
    fn drop(&mut self) {
        let _ = self.0.set_state(gst::State::Null);
    }
}
