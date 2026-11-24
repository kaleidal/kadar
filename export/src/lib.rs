#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

use std::{
    ops::Range,
    path::PathBuf,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

use anyhow::Result;

#[cfg(target_os = "linux")]
use linux::transcode;
#[cfg(target_os = "windows")]
use windows::transcode;

const AUDIO_BITRATE: u32 = 192_000;
const AUDIO_RATE: u32 = 48_000;
const AUDIO_CHANNELS: u32 = 2;
const KEYFRAME_SECONDS: f64 = 2.0;
const PROGRESS_PACE: Duration = Duration::from_millis(100);

pub struct Job {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub span: Range<Duration>,
    pub tracks: Vec<Track>,
    pub quality: Quality,
}

#[derive(Clone, Copy)]
pub struct Track {
    pub index: usize,
    pub volume: f64,
}

#[derive(Clone, Copy)]
pub enum Quality {
    High,
    Balanced,
    Small,
}

impl Quality {
    fn bitrate(self, width: u32, height: u32, framerate: f64) -> u32 {
        let bits_per_pixel = match self {
            Self::High => 0.12,
            Self::Balanced => 0.07,
            Self::Small => 0.035,
        };
        (f64::from(width) * f64::from(height) * framerate * bits_per_pixel) as u32
    }
}

pub enum Outcome {
    Finished,
    Cancelled,
}

pub fn export(job: &Job, cancel: &AtomicBool, mut progress: impl FnMut(f64)) -> Result<Outcome> {
    let mut reported: Option<Instant> = None;
    let outcome = transcode(job, cancel, |fraction| {
        if reported.is_none_or(|at| at.elapsed() >= PROGRESS_PACE) {
            reported = Some(Instant::now());
            progress(fraction);
        }
    });
    if !matches!(outcome, Ok(Outcome::Finished)) {
        let _ = std::fs::remove_file(&job.destination);
    }
    outcome
}

impl Job {
    fn fraction(&self, position: Duration) -> f64 {
        let length = (self.span.end - self.span.start).as_secs_f64();
        (position.saturating_sub(self.span.start).as_secs_f64() / length).clamp(0.0, 1.0)
    }
}
