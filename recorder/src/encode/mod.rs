#[cfg(target_os = "windows")]
pub mod mediafoundation;
pub mod nvenc;
pub mod opus;

use std::{sync::Arc, time::Duration};

#[derive(Clone)]
pub struct Packet {
    pub pts: Duration,
    pub data: Arc<[u8]>,
    pub keyframe: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    H264,
    #[cfg_attr(
        target_os = "windows",
        expect(dead_code, reason = "Windows can't play HEVC without a paid extension")
    )]
    Hevc,
}

impl Codec {
    #[cfg(target_os = "linux")]
    pub const PREFERRED: &[Self] = &[Self::Hevc, Self::H264];
    #[cfg(target_os = "windows")]
    pub const PREFERRED: &[Self] = &[Self::H264];

    fn bits_per_pixel(self) -> f64 {
        match self {
            Self::H264 => 0.18,
            Self::Hevc => 0.12,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Quality {
    Compact,
    Balanced,
    Best,
}

impl Quality {
    fn scale(self) -> f64 {
        match self {
            Self::Compact => 0.6,
            Self::Balanced => 1.0,
            Self::Best => 1.6,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub codec: Codec,
    pub width: u32,
    pub height: u32,
    pub framerate: u32,
    pub bitrate: u32,
}

impl Settings {
    pub fn new(codec: Codec, width: u32, height: u32, framerate: u32, quality: Quality) -> Self {
        let bitrate = (f64::from(width)
            * f64::from(height)
            * f64::from(framerate)
            * codec.bits_per_pixel()
            * quality.scale()) as u32;
        Self {
            codec,
            width,
            height,
            framerate,
            bitrate,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Audio {
    pub name: &'static str,
    /// Whether players should play the track without being asked. Tracks
    /// that repeat sound another track already holds start switched off.
    pub enabled: bool,
    pub channels: u16,
    pub pre_skip: u16,
}
