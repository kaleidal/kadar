use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result, bail};
use gstreamer::{self as gst, prelude::*};

use super::{chain, element};
use crate::{KEYFRAME_SECONDS, Quality};

const UNKNOWN_FRAMERATE: f64 = 60.0;

pub struct Branch {
    pub pipeline: gst::glib::WeakRef<gst::Pipeline>,
    pub mux: gst::Pad,
    pub quality: Quality,
    pub position: Arc<AtomicU64>,
}

impl Branch {
    pub fn attach(&self, pad: &gst::Pad) -> Result<()> {
        let pipeline = self.pipeline.upgrade().context("the export ended")?;
        let caps = pad.current_caps().context("the video has no format")?;
        let format = caps.structure(0).context("the video has no format")?;
        let (parser, decoder) = match format.name().as_str() {
            "video/x-h265" => ("h265parse", "nvh265dec"),
            "video/x-h264" => ("h264parse", "nvh264dec"),
            other => bail!("Kadar can't export {other} video"),
        };
        let width = format.get::<i32>("width")? as u32;
        let height = format.get::<i32>("height")? as u32;
        let framerate = format
            .get::<gst::Fraction>("framerate")
            .ok()
            .map(|rate| f64::from(rate.numer()) / f64::from(rate.denom()))
            .filter(|rate| *rate > 0.0)
            .unwrap_or(UNKNOWN_FRAMERATE);
        let bitrate = self.quality.bitrate(width, height, framerate) / 1000;

        let encoder = element("nvh264enc")
            .property_from_str("preset", "p2")
            .property_from_str("tune", "high-quality")
            .property_from_str("rc-mode", "vbr")
            .property("bitrate", bitrate)
            .property("max-bitrate", bitrate * 3 / 2)
            .property("gop-size", (framerate * KEYFRAME_SECONDS).round() as i32)
            .build()?;
        let elements = [
            element("queue").build()?,
            element(parser).build()?,
            element(decoder).build()?,
            encoder,
            element("h264parse").build()?,
            element("capsfilter")
                .property(
                    "caps",
                    gst::Caps::builder("video/x-h264")
                        .field("profile", "high")
                        .build(),
                )
                .build()?,
        ];
        chain(&pipeline, &elements)?;
        let position = self.position.clone();
        let decoded = elements[2]
            .static_pad("src")
            .expect("decoders have a source");
        decoded.add_probe(gst::PadProbeType::BUFFER, move |_, info| {
            if let Some(pts) = info.buffer().and_then(|buffer| buffer.pts()) {
                position.store(pts.nseconds(), Ordering::Relaxed);
            }
            gst::PadProbeReturn::Ok
        });
        elements[5]
            .static_pad("src")
            .expect("capsfilters have a source")
            .link(&self.mux)?;
        pad.link(&elements[0].static_pad("sink").expect("queues have a sink"))?;
        Ok(())
    }
}
