mod device;
mod mixer;
mod reader;
mod writer;

use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use anyhow::{Context, Result};
use windows::Win32::{
    Media::MediaFoundation::{
        IMFAttributes, MF_VERSION, MFCreateAttributes, MFSTARTUP_FULL, MFShutdown, MFStartup,
    },
    System::Com::{COINIT_MULTITHREADED, CoInitializeEx},
};

use crate::{Job, Outcome};
use device::Device;
use mixer::Mixer;
use reader::{Read, Reader};
use writer::Writer;

const TICKS_PER_SECOND: i64 = 10_000_000;

pub fn transcode(job: &Job, cancel: &AtomicBool, mut progress: impl FnMut(f64)) -> Result<Outcome> {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let _startup = Startup::new()?;
    let device = Device::new()?;
    let start = ticks(job.span.start);
    let end = ticks(job.span.end);

    let mut reader = Reader::open(&job.source, &device, &job.tracks)?;
    let format = reader.video_format()?;
    let mut writer = Writer::create(
        &job.destination,
        &device,
        &format,
        job.quality,
        !job.tracks.is_empty(),
    )?;
    let mut mixer = Mixer::new(&job.tracks, end - start);
    reader.seek(start)?;
    writer.begin()?;

    while !cancel.load(Ordering::Relaxed) {
        match reader.next()? {
            Read::Video(sample, time, duration) => {
                if time >= end {
                    reader.close_video()?;
                } else if time + duration > start {
                    let shown = time.max(start);
                    writer.video(&sample, shown - start, time + duration - shown)?;
                    progress(job.fraction(Duration::from_nanos((time.max(0) * 100) as u64)));
                }
            }
            Read::Audio(track, samples, time) => {
                mixer.push(track, time - start, &samples);
                if time >= end {
                    reader.close_audio(track)?;
                    mixer.end(track);
                }
                if let Some(block) = mixer.pull() {
                    writer.audio(&block)?;
                }
            }
            Read::Ended(track) => {
                if let Some(track) = track {
                    mixer.end(track);
                }
                if let Some(block) = mixer.pull() {
                    writer.audio(&block)?;
                }
            }
            Read::Done => {
                if let Some(block) = mixer.finish() {
                    writer.audio(&block)?;
                }
                writer.finish()?;
                return Ok(Outcome::Finished);
            }
        }
    }
    Ok(Outcome::Cancelled)
}

fn ticks(at: Duration) -> i64 {
    (at.as_nanos() / 100) as i64
}

fn attributes(size: u32) -> Result<IMFAttributes> {
    let mut attributes = None;
    unsafe { MFCreateAttributes(&mut attributes, size) }?;
    attributes.context("Media Foundation returned no attributes")
}

struct Startup;

impl Startup {
    fn new() -> Result<Self> {
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) }?;
        Ok(Self)
    }
}

impl Drop for Startup {
    fn drop(&mut self) {
        let _ = unsafe { MFShutdown() };
    }
}
