use std::{collections::VecDeque, time::Duration};

use crate::encode::{Packet, Settings};

pub struct Replay {
    length: Duration,
    packets: VecDeque<Packet>,
    track: Option<Settings>,
}

impl Replay {
    pub fn new(length: Duration) -> Self {
        Self {
            length,
            packets: VecDeque::new(),
            track: None,
        }
    }

    pub fn restart(&mut self, track: Settings) {
        self.packets.clear();
        self.track = Some(track);
    }

    pub fn push(&mut self, packet: Packet) {
        let cutoff = packet.pts.saturating_sub(self.length);
        self.packets.push_back(packet);
        while let Some(next) = self.next_keyframe()
            && self.packets[next].pts <= cutoff
        {
            self.packets.drain(..next);
        }
    }

    pub fn last(&self, length: Duration) -> Option<(Settings, Vec<Packet>)> {
        let newest = self.packets.back()?.pts;
        let cutoff = newest.saturating_sub(length);
        let start = self
            .packets
            .iter()
            .rposition(|packet| packet.keyframe && packet.pts <= cutoff)
            .or_else(|| self.packets.iter().position(|packet| packet.keyframe))?;
        Some((self.track?, self.packets.range(start..).cloned().collect()))
    }

    fn next_keyframe(&self) -> Option<usize> {
        self.packets
            .iter()
            .skip(1)
            .position(|packet| packet.keyframe)
            .map(|index| index + 1)
    }
}
