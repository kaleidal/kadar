use std::{io::Write, time::Duration};

use anyhow::Result;

use super::{
    atom::{Put, container, full, matrix},
    opus, video,
};
use crate::{
    encode::{
        Audio, Codec, Packet,
        opus::{FRAME_SAMPLES, SAMPLE_RATE},
    },
    replay::Clip,
};

const VIDEO_TIMESCALE: u32 = 90_000;
const UNDETERMINED_LANGUAGE: u16 = 0x55c4;

enum Media {
    Video {
        codec: Codec,
        width: u32,
        height: u32,
    },
    Audio,
}

pub struct Track<'a> {
    media: Media,
    name: &'static str,
    packets: &'a [Packet],
    timescale: u32,
    entry: Vec<u8>,
    durations: Vec<u32>,
    keyframes: Option<Vec<u32>>,
    delay: Duration,
    media_start: u64,
    pub sizes: Vec<u32>,
    pub offsets: Vec<u64>,
}

impl<'a> Track<'a> {
    pub fn video(clip: &'a Clip) -> Result<Self> {
        let frames = clip.frames.as_slice();
        let settings = clip.video;
        let start = frames[0].pts;
        let ticks: Vec<u64> = frames
            .iter()
            .map(|frame| ticks(frame.pts - start, VIDEO_TIMESCALE))
            .collect();
        let last = u64::from(VIDEO_TIMESCALE / settings.framerate);
        let durations = ticks
            .iter()
            .zip(
                ticks
                    .iter()
                    .skip(1)
                    .copied()
                    .chain(std::iter::once(ticks[ticks.len() - 1] + last)),
            )
            .map(|(current, next)| next.saturating_sub(*current).max(1) as u32)
            .collect();
        let keyframes = frames
            .iter()
            .enumerate()
            .filter(|(_, frame)| frame.keyframe)
            .map(|(index, _)| index as u32 + 1)
            .collect();
        Ok(Self {
            media: Media::Video {
                codec: settings.codec,
                width: settings.width,
                height: settings.height,
            },
            name: "Video",
            packets: frames,
            timescale: VIDEO_TIMESCALE,
            entry: video::sample_entry(&settings, &frames[0].data)?,
            durations,
            keyframes: Some(keyframes),
            delay: Duration::ZERO,
            media_start: 0,
            sizes: frames
                .iter()
                .map(|frame| video::sample_size(settings.codec, &frame.data))
                .collect(),
            offsets: vec![0; frames.len()],
        })
    }

    pub fn audio(audio: &Audio, packets: &'a [Packet], begins: Duration) -> Self {
        let first = packets[0].pts;
        let pre_skip = u64::from(audio.pre_skip);
        let (delay, media_start) = match first.checked_sub(begins) {
            Some(delay) => (delay, pre_skip),
            None => (
                Duration::ZERO,
                pre_skip + ticks(begins - first, SAMPLE_RATE),
            ),
        };
        Self {
            media: Media::Audio,
            name: audio.name,
            packets,
            timescale: SAMPLE_RATE,
            entry: opus::sample_entry(audio),
            durations: vec![FRAME_SAMPLES as u32; packets.len()],
            keyframes: None,
            delay,
            media_start,
            sizes: packets
                .iter()
                .map(|packet| packet.data.len() as u32)
                .collect(),
            offsets: vec![0; packets.len()],
        }
    }

    pub fn presentation(&self, sample: usize) -> Duration {
        self.packets[sample].pts
    }

    pub fn movie_duration(&self, timescale: u32) -> u64 {
        ticks(self.delay, timescale) + self.edited_duration(timescale)
    }

    pub fn write_sample(&self, sample: usize, output: &mut impl Write) -> Result<()> {
        let data = &self.packets[sample].data;
        match self.media {
            Media::Video { codec, .. } => {
                for unit in video::samples(codec, data) {
                    output.write_all(&(unit.len() as u32).to_be_bytes())?;
                    output.write_all(unit)?;
                }
            }
            Media::Audio => output.write_all(data)?,
        }
        Ok(())
    }

    pub fn atom(&self, id: u32, movie_timescale: u32) -> Vec<u8> {
        let mut children = vec![self.header(id, movie_timescale)];
        if !self.delay.is_zero() || self.media_start > 0 {
            children.push(self.edits(movie_timescale));
        }
        children.push(container(
            b"mdia",
            [self.media_header(), self.handler(), self.information()],
        ));
        container(b"trak", children)
    }

    fn media_duration(&self) -> u64 {
        self.durations
            .iter()
            .map(|duration| u64::from(*duration))
            .sum()
    }

    fn edited_duration(&self, timescale: u32) -> u64 {
        self.media_duration().saturating_sub(self.media_start) * u64::from(timescale)
            / u64::from(self.timescale)
    }

    fn header(&self, id: u32, movie_timescale: u32) -> Vec<u8> {
        let (group, volume, width, height) = match self.media {
            Media::Video { width, height, .. } => (0, 0, width, height),
            Media::Audio => (1, 0x0100, 0, 0),
        };
        full(b"tkhd", 0, 0x3, |bytes| {
            bytes.zeros(8);
            bytes.u32(id);
            bytes.u32(0);
            bytes.u32(self.movie_duration(movie_timescale) as u32);
            bytes.zeros(8);
            bytes.u16(0);
            bytes.u16(group);
            bytes.u16(volume);
            bytes.u16(0);
            matrix(bytes);
            bytes.u32(width << 16);
            bytes.u32(height << 16);
        })
    }

    fn edits(&self, movie_timescale: u32) -> Vec<u8> {
        let list = full(b"elst", 0, 0, |bytes| {
            let delayed = !self.delay.is_zero();
            bytes.u32(1 + u32::from(delayed));
            if delayed {
                bytes.u32(ticks(self.delay, movie_timescale) as u32);
                bytes.u32(u32::MAX);
                bytes.u32(0x0001_0000);
            }
            bytes.u32(self.edited_duration(movie_timescale) as u32);
            bytes.u32(self.media_start as u32);
            bytes.u32(0x0001_0000);
        });
        container(b"edts", [list])
    }

    fn media_header(&self) -> Vec<u8> {
        full(b"mdhd", 0, 0, |bytes| {
            bytes.zeros(8);
            bytes.u32(self.timescale);
            bytes.u32(self.media_duration() as u32);
            bytes.u16(UNDETERMINED_LANGUAGE);
            bytes.u16(0);
        })
    }

    fn handler(&self) -> Vec<u8> {
        full(b"hdlr", 0, 0, |bytes| {
            bytes.u32(0);
            bytes.extend_from_slice(match self.media {
                Media::Video { .. } => b"vide",
                Media::Audio => b"soun",
            });
            bytes.zeros(12);
            bytes.extend_from_slice(self.name.as_bytes());
            bytes.u8(0);
        })
    }

    fn information(&self) -> Vec<u8> {
        let media_header = match self.media {
            Media::Video { .. } => full(b"vmhd", 0, 1, |bytes| bytes.zeros(8)),
            Media::Audio => full(b"smhd", 0, 0, |bytes| bytes.zeros(4)),
        };
        let references = full(b"dref", 0, 0, |bytes| {
            bytes.u32(1);
            bytes.extend_from_slice(&full(b"url ", 0, 1, |_| {}));
        });
        container(
            b"minf",
            [
                media_header,
                container(b"dinf", [references]),
                self.samples(),
            ],
        )
    }

    fn samples(&self) -> Vec<u8> {
        let mut children = vec![
            full(b"stsd", 0, 0, |bytes| {
                bytes.u32(1);
                bytes.extend_from_slice(&self.entry);
            }),
            full(b"stts", 0, 0, |bytes| {
                let runs = runs(&self.durations);
                bytes.u32(runs.len() as u32);
                for (count, duration) in runs {
                    bytes.u32(count);
                    bytes.u32(duration);
                }
            }),
        ];
        if let Some(keyframes) = &self.keyframes {
            children.push(full(b"stss", 0, 0, |bytes| {
                bytes.u32(keyframes.len() as u32);
                keyframes.iter().for_each(|keyframe| bytes.u32(*keyframe));
            }));
        }
        children.push(full(b"stsc", 0, 0, |bytes| {
            bytes.u32(1);
            bytes.u32(1);
            bytes.u32(1);
            bytes.u32(1);
        }));
        children.push(full(b"stsz", 0, 0, |bytes| {
            bytes.u32(0);
            bytes.u32(self.sizes.len() as u32);
            self.sizes.iter().for_each(|size| bytes.u32(*size));
        }));
        children.push(full(b"co64", 0, 0, |bytes| {
            bytes.u32(self.offsets.len() as u32);
            self.offsets.iter().for_each(|offset| bytes.u64(*offset));
        }));
        container(b"stbl", children)
    }
}

fn ticks(duration: Duration, timescale: u32) -> u64 {
    (duration.as_nanos() * u128::from(timescale) / 1_000_000_000) as u64
}

fn runs(durations: &[u32]) -> Vec<(u32, u32)> {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for &duration in durations {
        match runs.last_mut() {
            Some((count, last)) if *last == duration => *count += 1,
            _ => runs.push((1, duration)),
        }
    }
    runs
}
