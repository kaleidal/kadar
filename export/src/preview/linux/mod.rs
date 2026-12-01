mod filmstrip;
mod waveforms;

use std::{
    path::Path,
    sync::{Mutex, OnceLock},
    time::Duration,
};

use anyhow::{Context, Result, anyhow};
use gstreamer::{self as gst, prelude::*};

pub use filmstrip::filmstrip;
pub use waveforms::waveforms;

const PADS_FOUND: &str = "kadar-pads-found";
const GPU_CONTEXT: &str = "gst.cuda.context";

static GPU: OnceLock<Mutex<Option<gst::Context>>> = OnceLock::new();

struct Pipeline(gst::Pipeline);

impl Pipeline {
    fn open(source: &Path) -> Result<(Self, gst::Element)> {
        gst::init()?;
        let pipeline = Self(gst::Pipeline::new());
        let gpu = GPU.get_or_init(Mutex::default);
        if let Some(context) = &*gpu.lock().expect("gpu lock") {
            pipeline.0.set_context(context);
        }
        pipeline
            .0
            .bus()
            .expect("pipelines have a bus")
            .set_sync_handler(|_, message| {
                if let gst::MessageView::HaveContext(shared) = message.view()
                    && shared.context().context_type() == GPU_CONTEXT
                {
                    *GPU.get_or_init(Mutex::default).lock().expect("gpu lock") =
                        Some(shared.context());
                }
                gst::BusSyncReply::Pass
            });
        let file = element("filesrc")
            .property("location", source.to_string_lossy().as_ref())
            .build()?;
        let demux = element("qtdemux").build()?;
        pipeline.0.add_many([&file, &demux])?;
        file.link(&demux)?;
        demux.connect_no_more_pads(|demux| {
            let _ = demux.post_message(
                gst::message::Application::builder(gst::Structure::new_empty(PADS_FOUND))
                    .src(demux)
                    .build(),
            );
        });
        Ok((pipeline, demux))
    }

    fn preroll(&self) -> Result<()> {
        self.0.set_state(gst::State::Paused)?;
        self.wait(gst::MessageType::Application)?;
        let (changed, ..) = self.0.state(gst::ClockTime::NONE);
        changed.map_err(|_| {
            self.failure()
                .unwrap_or_else(|| anyhow!("the clip couldn't be read"))
        })?;
        Ok(())
    }

    fn wait(&self, kind: gst::MessageType) -> Result<()> {
        let message = self
            .0
            .bus()
            .expect("pipelines have a bus")
            .timed_pop_filtered(gst::ClockTime::NONE, &[kind, gst::MessageType::Error])
            .expect("waiting without a timeout always yields a message");
        match message.view() {
            gst::MessageView::Error(error) => Err(anyhow!("{}", error.error())),
            _ => Ok(()),
        }
    }

    fn failure(&self) -> Option<anyhow::Error> {
        let message = self
            .0
            .bus()
            .expect("pipelines have a bus")
            .pop_filtered(&[gst::MessageType::Error])?;
        match message.view() {
            gst::MessageView::Error(error) => Some(anyhow!("{}", error.error())),
            _ => None,
        }
    }

    fn duration(&self) -> Result<Duration> {
        let duration = self
            .0
            .query_duration::<gst::ClockTime>()
            .context("the clip has no length")?;
        Ok(Duration::from_nanos(duration.nseconds()))
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        let _ = self.0.set_state(gst::State::Null);
    }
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

fn time(at: Duration) -> gst::ClockTime {
    gst::ClockTime::from_nseconds(at.as_nanos() as u64)
}
