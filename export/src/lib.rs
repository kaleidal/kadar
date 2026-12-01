#[cfg(target_os = "linux")]
mod linux;
pub mod preview;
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
const NANOS_PER_SECOND: u64 = 1_000_000_000;
const PROGRESS_PACE: Duration = Duration::from_millis(100);

pub struct Job {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub edit: Edit,
    pub tracks: Vec<Track>,
    pub quality: Quality,
}

#[derive(Clone)]
pub struct Edit {
    pub segments: Vec<Range<Duration>>,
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
    fn fraction(&self, output: Duration) -> f64 {
        (output.as_secs_f64() / self.edit.length().as_secs_f64()).clamp(0.0, 1.0)
    }
}

impl Edit {
    pub fn length(&self) -> Duration {
        self.segments
            .iter()
            .map(|segment| segment.end - segment.start)
            .sum()
    }

    pub fn bounds(&self) -> Range<Duration> {
        let first = self.segments.first().expect("an edit keeps a segment");
        let last = self.segments.last().expect("an edit keeps a segment");
        first.start..last.end
    }

    pub fn output(&self, source: Duration) -> Option<Duration> {
        self.timeline()
            .find(|(segment, _)| segment.contains(&source))
            .map(|(segment, output)| output + (source - segment.start))
    }

    fn kept(&self, span: &Range<Duration>) -> Option<(Range<Duration>, Duration)> {
        self.timeline()
            .find(|(segment, _)| span.start < segment.end && segment.start < span.end)
            .map(|(segment, output)| {
                let start = span.start.max(segment.start);
                (
                    start..span.end.min(segment.end),
                    output + (start - segment.start),
                )
            })
    }

    fn cut(&self, start: Duration, frames: usize, rate: u32) -> Option<Cut> {
        let first = frame(start, rate);
        let last = first + frames as u64;
        self.timeline().find_map(|(segment, output)| {
            let opening = frame(segment.start, rate);
            let placed = frame(output, rate);
            let closing = opening + frame(output + (segment.end - segment.start), rate) - placed;
            let from = first.max(opening);
            let to = last.min(closing);
            (from < to).then(|| Cut {
                skip: (from - first) as usize,
                frames: (to - from) as usize,
                at: placed + (from - opening),
            })
        })
    }

    fn timeline(&self) -> impl Iterator<Item = (&Range<Duration>, Duration)> {
        self.segments
            .iter()
            .scan(Duration::ZERO, |output, segment| {
                let start = *output;
                *output += segment.end - segment.start;
                Some((segment, start))
            })
    }
}

struct Cut {
    skip: usize,
    frames: usize,
    at: u64,
}

fn frame(at: Duration, rate: u32) -> u64 {
    let nanos_per_second = u128::from(NANOS_PER_SECOND);
    ((at.as_nanos() * u128::from(rate) + nanos_per_second / 2) / nanos_per_second) as u64
}
