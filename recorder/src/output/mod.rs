mod clip;
mod recording;
mod replay;

use std::time::Duration;

use tokio::sync::watch;

use crate::encode::{Audio, Packet, Settings};
use recording::Recording;
use replay::Replay;

pub use clip::{Clips, Thumbnail};
pub use replay::Clip;

pub struct Output {
    replay: Replay,
    video: Option<Settings>,
    audio: Vec<Audio>,
    recording: Option<Recording>,
    seen: watch::Sender<bool>,
}

impl Output {
    pub fn new(length: Duration) -> Self {
        Self {
            replay: Replay::new(length),
            video: None,
            audio: Vec::new(),
            recording: None,
            seen: watch::Sender::new(false),
        }
    }

    pub fn seen(&self) -> watch::Receiver<bool> {
        self.seen.subscribe()
    }

    pub fn add_audio(&mut self, format: Audio) -> usize {
        self.audio.push(format);
        if let Some(recording) = &self.recording {
            recording.audio(format);
        }
        self.replay.add_audio(format)
    }

    pub fn restart(&mut self, video: Settings) {
        self.video = Some(video);
        if let Some(recording) = &self.recording {
            recording.video(video);
        }
        self.replay.restart(video);
    }

    pub fn push_frame(&mut self, packet: Packet) {
        if let Some(recording) = &self.recording {
            recording.frame(packet.clone());
        }
        self.replay.push_frame(packet);
        self.seen
            .send_if_modified(|seen| !std::mem::replace(seen, true));
    }

    pub fn push_audio(&mut self, track: usize, packet: Packet) {
        if let Some(recording) = &self.recording {
            recording.sound(track, packet.clone());
        }
        self.replay.push_audio(track, packet);
    }
}
