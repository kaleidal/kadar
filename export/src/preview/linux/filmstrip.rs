use std::{
    path::Path,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use gstreamer::{self as gst, prelude::*};
use gstreamer_app::AppSink;
use gstreamer_video::{VideoFrameExt, VideoFrameRef, VideoInfo};
use jpeg_encoder::ColorType;

use super::{Pipeline, chain, element, time};
use crate::preview::{Filmstrip, KEYFRAME_SPACING, frame_count, frame_width, sprite::Sprite};

const DECODERS: [(&str, &str, &[&str]); 2] = [
    (
        "video/x-h265",
        "h265parse",
        &["nvh265dec", "vah265dec", "avdec_h265"],
    ),
    (
        "video/x-h264",
        "h264parse",
        &["nvh264dec", "vah264dec", "avdec_h264"],
    ),
];

struct Output {
    sink: AppSink,
    width: u32,
    height: u32,
}

pub fn filmstrip(source: &Path, height: u32, every: Duration) -> Result<Filmstrip> {
    let (pipeline, demux) = Pipeline::open(source)?;
    let output = Arc::new(OnceLock::new());
    let attached = output.clone();
    let weak = pipeline.0.downgrade();
    demux.connect_pad_added(move |demux, pad| {
        if !pad.name().starts_with("video_") || attached.get().is_some() {
            return;
        }
        let branch = weak
            .upgrade()
            .context("the preview ended")
            .and_then(|pipeline| attach(&pipeline, pad, height, every));
        match branch {
            Ok(branch) => {
                let _ = attached.set(branch);
            }
            Err(error) => gst::element_error!(demux, gst::StreamError::Failed, ["{error:#}"]),
        }
    });

    pipeline.preroll()?;
    let duration = pipeline.duration()?;
    let output = output.get().context("the clip has no video")?;
    let seek = gst::event::Seek::builder(
        1.0,
        gst::SeekFlags::FLUSH
            | gst::SeekFlags::TRICKMODE
            | gst::SeekFlags::TRICKMODE_KEY_UNITS
            | gst::SeekFlags::TRICKMODE_NO_AUDIO,
        gst::SeekType::Set,
        gst::ClockTime::ZERO,
        gst::SeekType::None,
        gst::ClockTime::NONE,
    )
    .trickmode_interval(time(every.saturating_sub(KEYFRAME_SPACING)))
    .build();
    ensure!(
        pipeline.0.send_event(seek),
        "couldn't skip between keyframes"
    );
    pipeline.0.set_state(gst::State::Playing)?;

    let frames = frame_count(duration, every);
    let mut sprite = Sprite::new(frames, output.width, output.height, ColorType::Rgba)?;
    let mut filled = 0;
    while let Ok(sample) = output.sink.pull_sample() {
        let buffer = sample.buffer().context("the frame is empty")?;
        let at = buffer.pts().context("the frame has no time")?;
        let index = slot(at.into(), every).min(frames - 1);
        if index < filled {
            continue;
        }
        let info = VideoInfo::from_caps(sample.caps().context("the frame has no format")?)?;
        let frame = VideoFrameRef::from_buffer_ref_readable(buffer, &info)?;
        sprite.place(
            index,
            frame.plane_data(0)?,
            frame.plane_stride()[0] as usize,
        );
        sprite.repeat(index, filled..index);
        filled = index + 1;
    }
    if let Some(error) = pipeline.failure() {
        return Err(error);
    }
    ensure!(filled > 0, "the clip has no frames");
    sprite.repeat(filled - 1, filled..frames);
    sprite.encode(every)
}

fn attach(
    pipeline: &gst::Pipeline,
    pad: &gst::Pad,
    height: u32,
    every: Duration,
) -> Result<Output> {
    let caps = pad.current_caps().context("the video has no format")?;
    let format = caps.structure(0).context("the video has no format")?;
    let Some((_, parser, decoders)) = DECODERS.iter().find(|(name, ..)| format.name() == *name)
    else {
        bail!("Kadar can't preview {} video", format.name());
    };
    let decoder = decoders
        .iter()
        .find_map(|name| gst::ElementFactory::find(name))
        .context("there's no video decoder; install GStreamer's nvcodec, va or libav plugins")?;
    let width = frame_width(
        height,
        format.get::<i32>("width")? as u32,
        format.get::<i32>("height")? as u32,
    );

    let sink = AppSink::builder()
        .sync(false)
        .caps(
            &gst::Caps::builder("video/x-raw")
                .field("format", "RGBA")
                .field("width", width as i32)
                .field("height", height as i32)
                .field("pixel-aspect-ratio", gst::Fraction::new(1, 1))
                .build(),
        )
        .build();
    let elements = [
        element(parser).build()?,
        decoder.create().build()?,
        element("queue").build()?,
        element("videoconvertscale")
            .property("n-threads", 0u32)
            .build()?,
        sink.clone().upcast(),
    ];
    chain(pipeline, &elements)?;
    pad.add_probe(
        gst::PadProbeType::BUFFER | gst::PadProbeType::EVENT_FLUSH,
        skipper(every),
    );
    pad.link(&elements[0].static_pad("sink").expect("parsers have a sink"))?;
    Ok(Output {
        sink,
        width,
        height,
    })
}

fn skipper(
    every: Duration,
) -> impl Fn(&gst::Pad, &mut gst::PadProbeInfo) -> gst::PadProbeReturn + Send + Sync + 'static {
    let taken = AtomicI64::new(-1);
    move |_, info| {
        if let Some(gst::PadProbeData::Event(event)) = &info.data
            && event.type_() == gst::EventType::FlushStop
        {
            taken.store(-1, Ordering::Relaxed);
        }
        let Some(at) = info.buffer().and_then(|buffer| buffer.pts()) else {
            return gst::PadProbeReturn::Ok;
        };
        let index = i64::from(slot(at.into(), every));
        if taken.fetch_max(index, Ordering::Relaxed) < index {
            gst::PadProbeReturn::Ok
        } else {
            gst::PadProbeReturn::Drop
        }
    }
}

fn slot(at: Duration, every: Duration) -> u32 {
    ((at + KEYFRAME_SPACING / 2).as_nanos() / every.as_nanos()) as u32
}
