use std::collections::VecDeque;

use super::TICKS_PER_SECOND;
use crate::{AUDIO_CHANNELS, AUDIO_RATE, Track};

const CHANNELS: usize = AUDIO_CHANNELS as usize;

pub struct Mixer {
    inputs: Vec<Input>,
    pending: VecDeque<f32>,
    emitted: i64,
    length: i64,
}

struct Input {
    index: usize,
    volume: f32,
    reached: i64,
    ended: bool,
}

impl Mixer {
    pub fn new(tracks: &[Track], span: i64) -> Self {
        Self {
            inputs: tracks
                .iter()
                .map(|track| Input {
                    index: track.index,
                    volume: track.volume as f32,
                    reached: 0,
                    ended: false,
                })
                .collect(),
            pending: VecDeque::new(),
            emitted: 0,
            length: frames(span),
        }
    }

    pub fn push(&mut self, index: usize, offset: i64, stereo: &[f32]) {
        let Some(input) = self.inputs.iter_mut().find(|input| input.index == index) else {
            return;
        };
        let first = frames(offset);
        let count = (stereo.len() / CHANNELS) as i64;
        let from = (self.emitted - first).clamp(0, count);
        let to = (self.length - first).clamp(from, count);
        input.reached = input.reached.max(first + to);
        let needed = ((first + to - self.emitted).max(0) as usize) * CHANNELS;
        if self.pending.len() < needed {
            self.pending.resize(needed, 0.0);
        }
        for frame in from..to {
            let at = ((first + frame - self.emitted) as usize) * CHANNELS;
            for channel in 0..CHANNELS {
                self.pending[at + channel] +=
                    stereo[frame as usize * CHANNELS + channel] * input.volume;
            }
        }
    }

    pub fn end(&mut self, index: usize) {
        if let Some(input) = self.inputs.iter_mut().find(|input| input.index == index) {
            input.ended = true;
        }
    }

    pub fn pull(&mut self) -> Option<Vec<i16>> {
        let ready = self
            .inputs
            .iter()
            .filter(|input| !input.ended)
            .map(|input| input.reached)
            .min()
            .unwrap_or(self.emitted + (self.pending.len() / CHANNELS) as i64);
        self.drain(ready)
    }

    pub fn finish(&mut self) -> Option<Vec<i16>> {
        self.inputs.iter_mut().for_each(|input| input.ended = true);
        self.pull()
    }

    fn drain(&mut self, until: i64) -> Option<Vec<i16>> {
        let count = (until - self.emitted).max(0) as usize * CHANNELS;
        if count == 0 {
            return None;
        }
        self.emitted = until;
        Some(
            self.pending
                .drain(..count.min(self.pending.len()))
                .map(|sample| (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)
                .collect(),
        )
    }
}

fn frames(ticks: i64) -> i64 {
    ticks * i64::from(AUDIO_RATE) / TICKS_PER_SECOND
}
