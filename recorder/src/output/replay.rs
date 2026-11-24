use std::{collections::VecDeque, time::Duration};

use crate::encode::{Audio, Packet, Settings, opus::FRAME_DURATION};

pub struct Clip {
    pub video: Settings,
    pub frames: Vec<Packet>,
    pub audio: Vec<(Audio, Vec<Packet>)>,
}

struct AudioTrack {
    format: Audio,
    packets: VecDeque<Packet>,
}

pub struct Replay {
    length: Duration,
    video: Option<Settings>,
    frames: VecDeque<Packet>,
    audio: Vec<AudioTrack>,
}

impl Replay {
    pub fn new(length: Duration) -> Self {
        Self {
            length,
            video: None,
            frames: VecDeque::new(),
            audio: Vec::new(),
        }
    }

    pub fn add_audio(&mut self, format: Audio) -> usize {
        self.audio.push(AudioTrack {
            format,
            packets: VecDeque::new(),
        });
        self.audio.len() - 1
    }

    pub fn restart(&mut self, video: Settings) {
        self.frames.clear();
        self.video = Some(video);
    }

    pub fn push_frame(&mut self, packet: Packet) {
        let cutoff = packet.pts.saturating_sub(self.length);
        self.frames.push_back(packet);
        while let Some(next) = self.next_keyframe()
            && self.frames[next].pts <= cutoff
        {
            self.frames.drain(..next);
        }
    }

    pub fn push_audio(&mut self, track: usize, packet: Packet) {
        let oldest = self
            .frames
            .front()
            .map_or_else(|| packet.pts.saturating_sub(self.length), |frame| frame.pts);
        let packets = &mut self.audio[track].packets;
        packets.push_back(packet);
        while packets
            .front()
            .is_some_and(|packet| packet.pts + FRAME_DURATION < oldest)
        {
            packets.pop_front();
        }
    }

    pub fn last(&self, length: Duration) -> Option<Clip> {
        let newest = self.frames.back()?.pts;
        let cutoff = newest.saturating_sub(length);
        let start = self
            .frames
            .iter()
            .rposition(|packet| packet.keyframe && packet.pts <= cutoff)
            .or_else(|| self.frames.iter().position(|packet| packet.keyframe))?;
        let begins = self.frames[start].pts;
        let audio = self
            .audio
            .iter()
            .map(|track| {
                let packets = track
                    .packets
                    .iter()
                    .filter(|packet| packet.pts + FRAME_DURATION > begins && packet.pts <= newest)
                    .cloned()
                    .collect();
                (track.format, packets)
            })
            .collect();
        Some(Clip {
            video: self.video?,
            frames: self.frames.range(start..).cloned().collect(),
            audio,
        })
    }

    fn next_keyframe(&self) -> Option<usize> {
        self.frames
            .iter()
            .skip(1)
            .position(|packet| packet.keyframe)
            .map(|index| index + 1)
    }
}
