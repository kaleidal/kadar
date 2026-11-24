pub mod nvenc;
pub mod opus;

use std::{sync::Arc, time::Duration};

#[derive(Clone)]
pub struct Packet {
    pub pts: Duration,
    pub data: Arc<[u8]>,
    pub keyframe: bool,
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub width: u32,
    pub height: u32,
    pub framerate: u32,
    pub bitrate: u32,
}

impl Settings {
    pub fn new(width: u32, height: u32, framerate: u32) -> Self {
        let bits_per_pixel = 0.12;
        let bitrate =
            (f64::from(width) * f64::from(height) * f64::from(framerate) * bits_per_pixel) as u32;
        Self {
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
    pub channels: u16,
    pub pre_skip: u16,
}
