#[cfg(target_os = "linux")]
mod linux;
mod peaks;
mod sprite;
#[cfg(target_os = "windows")]
pub(crate) mod windows;

use std::{path::Path, time::Duration};

use anyhow::{Result, ensure};

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "windows")]
use windows as platform;

const KEYFRAME_SPACING: Duration = Duration::from_secs(1);

pub struct Filmstrip {
    pub jpeg: Vec<u8>,
    pub frames: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub every: Duration,
}

pub fn filmstrip(source: &Path, height: u32, every: Duration) -> Result<Filmstrip> {
    ensure!(height > 0, "a filmstrip needs a height");
    ensure!(!every.is_zero(), "a filmstrip needs time between frames");
    platform::filmstrip(source, height, every)
}

pub fn waveforms(source: &Path, per_second: u32) -> Result<Vec<Vec<u8>>> {
    ensure!(
        per_second > 0,
        "a waveform needs at least one bucket per second"
    );
    platform::waveforms(source, per_second)
}

fn frame_count(duration: Duration, every: Duration) -> u32 {
    (duration.div_duration_f64(every).ceil() as u32).max(1)
}

fn frame_width(height: u32, video_width: u32, video_height: u32) -> u32 {
    ((u64::from(height) * u64::from(video_width) + u64::from(video_height) / 2)
        / u64::from(video_height))
    .max(1) as u32
}
