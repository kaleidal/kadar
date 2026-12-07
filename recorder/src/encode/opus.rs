use std::time::Duration;

use anyhow::Result;
use opus::{Application, Bitrate, Channels};

use super::{Audio, Packet};

pub const SAMPLE_RATE: u32 = 48_000;
pub const FRAME_SAMPLES: usize = 960;
pub const FRAME_DURATION: Duration = Duration::from_millis(20);
const MAX_PACKET: usize = 4000;
const DRIFT: Duration = Duration::from_millis(40);

pub struct Encoder {
    encoder: opus::Encoder,
    channels: usize,
    pending: Vec<f32>,
    start: Option<Duration>,
    output: Box<[u8]>,
}

impl Encoder {
    pub fn new(
        name: &'static str,
        enabled: bool,
        channels: u16,
        bitrate: i32,
    ) -> Result<(Self, Audio)> {
        let layout = if channels == 1 {
            Channels::Mono
        } else {
            Channels::Stereo
        };
        let mut encoder = opus::Encoder::new(SAMPLE_RATE, layout, Application::Audio)?;
        encoder.set_bitrate(Bitrate::Bits(bitrate))?;
        let pre_skip = encoder.get_lookahead()? as u16;
        let channels = usize::from(channels);
        Ok((
            Self {
                encoder,
                channels,
                pending: Vec::with_capacity(FRAME_SAMPLES * channels * 2),
                start: None,
                output: vec![0; MAX_PACKET].into_boxed_slice(),
            },
            Audio {
                name,
                enabled,
                channels: channels as u16,
                pre_skip,
            },
        ))
    }

    pub fn push(
        &mut self,
        samples: &[f32],
        captured: Duration,
        mut sink: impl FnMut(Packet),
    ) -> Result<()> {
        let expected = self
            .start
            .map(|start| start + samples_duration(self.pending.len() / self.channels));
        if expected.is_none_or(|expected| expected.abs_diff(captured) > DRIFT) {
            self.pending.clear();
            self.start = Some(captured);
        }
        self.pending.extend_from_slice(samples);
        let frame = FRAME_SAMPLES * self.channels;
        let mut consumed = 0;
        while self.pending.len() - consumed >= frame {
            let size = self
                .encoder
                .encode_float(&self.pending[consumed..consumed + frame], &mut self.output)?;
            let start = self
                .start
                .as_mut()
                .expect("pending samples have a start time");
            sink(Packet {
                pts: *start,
                data: self.output[..size].into(),
                keyframe: true,
            });
            *start += FRAME_DURATION;
            consumed += frame;
        }
        self.pending.drain(..consumed);
        Ok(())
    }
}

pub fn samples_duration(samples: usize) -> Duration {
    Duration::from_nanos(samples as u64 * 1_000_000_000 / u64::from(SAMPLE_RATE))
}
