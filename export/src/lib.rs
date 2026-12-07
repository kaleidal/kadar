mod faststart;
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

use anyhow::{Context, Result};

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

/// The parts of the source to keep, in order, each placed where it starts in
/// the export. Time between them holds the last frame, in silence.
#[derive(Clone)]
pub struct Edit {
    pub segments: Vec<Segment>,
}

#[derive(Clone)]
pub struct Segment {
    pub source: Range<Duration>,
    pub at: Duration,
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
    let outcome = outcome.and_then(|outcome| {
        if matches!(outcome, Outcome::Finished) {
            faststart::faststart(&job.destination)
                .context("couldn't put the file's index first")?;
        }
        Ok(outcome)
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
            .last()
            .map(|last| last.at + (last.source.end - last.source.start))
            .unwrap_or_default()
    }

    pub fn bounds(&self) -> Range<Duration> {
        let first = self.segments.first().expect("an edit keeps a segment");
        let last = self.segments.last().expect("an edit keeps a segment");
        first.source.start..last.source.end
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
            .map(|segment| (&segment.source, segment.at))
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Edit, Segment};

    fn seconds(value: f64) -> Duration {
        Duration::from_secs_f64(value)
    }

    fn edit() -> Edit {
        Edit {
            segments: vec![
                Segment {
                    source: seconds(2.0)..seconds(4.0),
                    at: seconds(1.0),
                },
                Segment {
                    source: seconds(6.0)..seconds(9.0),
                    at: seconds(5.0),
                },
            ],
        }
    }

    #[test]
    fn segments_keep_their_place() {
        let edit = edit();
        assert_eq!(edit.length(), seconds(8.0));
        assert_eq!(edit.output(seconds(3.0)), Some(seconds(2.0)));
        assert_eq!(edit.output(seconds(7.0)), Some(seconds(6.0)));
        assert_eq!(edit.output(seconds(5.0)), None);
    }

    #[test]
    fn audio_lands_after_a_gap() {
        let cut = edit().cut(seconds(6.0), 48_000, 48_000).expect("kept");
        assert_eq!((cut.skip, cut.frames, cut.at), (0, 48_000, 5 * 48_000));
    }
}
