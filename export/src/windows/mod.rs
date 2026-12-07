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

use crate::{AUDIO_CHANNELS, AUDIO_RATE, Job, Outcome, frame};
use device::Device;
use mixer::Mixer;
use reader::{Read, Reader};
use writer::Writer;

const TICKS_PER_SECOND: i64 = 10_000_000;
const CHANNELS: usize = AUDIO_CHANNELS as usize;

pub fn transcode(job: &Job, cancel: &AtomicBool, mut progress: impl FnMut(f64)) -> Result<Outcome> {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let _startup = Startup::new()?;
    let device = Device::new().context("couldn't set up the graphics card")?;
    let bounds = job.edit.bounds();
    let end = ticks(bounds.end);

    let mut reader =
        Reader::open(&job.source, &device, &job.tracks).context("couldn't open the clip")?;
    let format = reader
        .video_format()
        .context("couldn't read the clip's video")?;
    let mut writer = Writer::create(
        &job.destination,
        &device,
        &format,
        job.quality,
        !job.tracks.is_empty(),
    )
    .context("couldn't set up the encoder")?;
    let mut mixer = Mixer::new(&job.tracks, frame(job.edit.length(), AUDIO_RATE));
    reader
        .seek(ticks(bounds.start))
        .context("couldn't find where the edit starts")?;
    writer.begin().context("couldn't start writing")?;

    while !cancel.load(Ordering::Relaxed) {
        match reader.next().context("couldn't read the next frame")? {
            Read::Video(sample, time, duration) => {
                if time >= end {
                    reader.close_video()?;
                } else if let Some((kept, output)) = job
                    .edit
                    .kept(&(duration_of(time)..duration_of(time + duration)))
                {
                    writer
                        .video(&sample, ticks(output), ticks(kept.end - kept.start))
                        .context("couldn't write a frame")?;
                    progress(job.fraction(output));
                }
            }
            Read::Audio(track, samples, time) => {
                let frames = samples.len() / CHANNELS;
                if let Some(cut) = job.edit.cut(duration_of(time), frames, AUDIO_RATE) {
                    let kept = cut.skip * CHANNELS..(cut.skip + cut.frames) * CHANNELS;
                    mixer.push(track, cut.at, &samples[kept]);
                }
                if time >= end {
                    reader.close_audio(track)?;
                    mixer.end(track);
                }
                if let Some(block) = mixer.pull() {
                    writer.audio(&block).context("couldn't write sound")?;
                }
            }
            Read::Ended(track) => {
                if let Some(track) = track {
                    mixer.end(track);
                }
                if let Some(block) = mixer.pull() {
                    writer.audio(&block).context("couldn't write sound")?;
                }
            }
            Read::Done => {
                if let Some(block) = mixer.finish() {
                    writer.audio(&block).context("couldn't write sound")?;
                }
                writer.finish().context("couldn't finish the file")?;
                return Ok(Outcome::Finished);
            }
        }
    }
    Ok(Outcome::Cancelled)
}

fn ticks(at: Duration) -> i64 {
    (at.as_nanos() / 100) as i64
}

fn duration_of(ticks: i64) -> Duration {
    Duration::from_nanos(ticks.max(0) as u64 * 100)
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
