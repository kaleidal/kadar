use std::{collections::HashMap, sync::Arc};

use anyhow::{Context, Result};
use gstreamer::{self as gst, prelude::*};

use super::{chain, element, retime};
use crate::{AUDIO_BITRATE, AUDIO_CHANNELS, AUDIO_RATE, Edit, Track};

const ENCODERS: [(&str, u64); 2] = [("fdkaacenc", 2048), ("avenc_aac", 1024)];

pub struct Mixer {
    pipeline: gst::glib::WeakRef<gst::Pipeline>,
    inputs: HashMap<usize, gst::Pad>,
    edit: Arc<Edit>,
}

impl Mixer {
    pub fn new(
        pipeline: &gst::Pipeline,
        mux: &gst::Element,
        tracks: &[Track],
        edit: Arc<Edit>,
    ) -> Result<Self> {
        let (factory, priming) = ENCODERS
            .into_iter()
            .find_map(|(name, priming)| Some((gst::ElementFactory::find(name)?, priming)))
            .context("there's no AAC encoder; install GStreamer's fdkaac or libav plugins")?;
        let priming = (priming * gst::ClockTime::SECOND.nseconds() / u64::from(AUDIO_RATE)) as i64;
        let encoder = factory
            .create()
            .property_from_str("bitrate", &AUDIO_BITRATE.to_string())
            .build()?;
        let mixer = element("audiomixer").build()?;
        let elements = [
            mixer.clone(),
            element("capsfilter")
                .property(
                    "caps",
                    gst::Caps::builder("audio/x-raw")
                        .field("format", "F32LE")
                        .field("rate", AUDIO_RATE as i32)
                        .field("channels", AUDIO_CHANNELS as i32)
                        .build(),
                )
                .build()?,
            element("audioconvert").build()?,
            encoder,
        ];
        chain(pipeline, &elements)?;
        elements[3].link_pads(None, mux, Some("audio_%u"))?;
        let inputs = tracks
            .iter()
            .map(|track| {
                let pad = mixer
                    .request_pad_simple("sink_%u")
                    .context("audiomixer has no inputs")?;
                pad.set_property("volume", track.volume);
                pad.set_offset(-priming);
                Ok((track.index, pad))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            pipeline: pipeline.downgrade(),
            inputs,
            edit,
        })
    }

    pub fn carries(&self, index: usize) -> bool {
        self.inputs.contains_key(&index)
    }

    pub fn attach(&self, pad: &gst::Pad, index: usize) -> Result<()> {
        let pipeline = self.pipeline.upgrade().context("the export ended")?;
        let elements = [
            element("opusdec").build()?,
            element("audioconvert").build()?,
            element("audioresample").build()?,
        ];
        chain(&pipeline, &elements)?;
        let resampled = elements[2]
            .static_pad("src")
            .expect("audioresample has a source");
        retime::audio(&resampled, self.edit.clone());
        resampled.link(&self.inputs[&index])?;
        pad.link(
            &elements[0]
                .static_pad("sink")
                .expect("decoders have a sink"),
        )?;
        Ok(())
    }
}
