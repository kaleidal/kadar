use std::{io::Write, time::Duration};

use anyhow::Result;

use super::{
    atom::{Put, container, full, matrix},
    opus, video,
};
use crate::encode::{Audio, Codec, Settings, opus::SAMPLE_RATE};

pub const VIDEO_TIMESCALE: u32 = 90_000;
const UNDETERMINED_LANGUAGE: u16 = 0x55c4;

enum Media {
    Video {
        codec: Codec,
        width: u32,
        height: u32,
    },
    Audio,
}

pub struct Track {
    media: Media,
    name: &'static str,
    enabled: bool,
    pub timescale: u32,
    entry: Vec<u8>,
    delay: Duration,
    media_start: u64,
}

impl Track {
    pub fn video(settings: &Settings, keyframe: &[u8]) -> Result<Self> {
        Ok(Self {
            media: Media::Video {
                codec: settings.codec,
                width: settings.width,
                height: settings.height,
            },
            name: "Video",
            enabled: true,
            timescale: VIDEO_TIMESCALE,
            entry: video::sample_entry(settings, keyframe)?,
            delay: Duration::ZERO,
            media_start: 0,
        })
    }

    pub fn audio(audio: &Audio, first: Duration, begins: Duration) -> Self {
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
            enabled: audio.enabled,
            timescale: SAMPLE_RATE,
            entry: opus::sample_entry(audio),
            delay,
            media_start,
        }
    }

    pub fn is_video(&self) -> bool {
        matches!(self.media, Media::Video { .. })
    }

    pub fn sample_size(&self, data: &[u8]) -> u32 {
        match self.media {
            Media::Video { codec, .. } => video::sample_size(codec, data),
            Media::Audio => data.len() as u32,
        }
    }

    pub fn write_sample(&self, data: &[u8], output: &mut impl Write) -> Result<()> {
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

    pub fn movie_duration(&self, duration: u64, timescale: u32) -> u64 {
        ticks(self.delay, timescale) + self.edited_duration(duration, timescale)
    }

    pub fn atom(
        &self,
        id: u32,
        movie_timescale: u32,
        duration: u64,
        tables: Vec<Vec<u8>>,
    ) -> Vec<u8> {
        let mut children = vec![self.header(id, movie_timescale, duration)];
        if !self.delay.is_zero() || self.media_start > 0 {
            children.push(self.edits(movie_timescale, duration));
        }
        children.push(container(
            b"mdia",
            [
                self.media_header(duration),
                self.handler(),
                self.information(tables),
            ],
        ));
        container(b"trak", children)
    }

    fn edited_duration(&self, duration: u64, timescale: u32) -> u64 {
        duration.saturating_sub(self.media_start) * u64::from(timescale) / u64::from(self.timescale)
    }

    fn header(&self, id: u32, movie_timescale: u32, duration: u64) -> Vec<u8> {
        let (group, volume, width, height) = match self.media {
            Media::Video { width, height, .. } => (0, 0, width, height),
            Media::Audio => (1, 0x0100, 0, 0),
        };
        let flags = if self.enabled { 0x3 } else { 0x2 };
        full(b"tkhd", 0, flags, |bytes| {
            bytes.zeros(8);
            bytes.u32(id);
            bytes.u32(0);
            bytes.u32(self.movie_duration(duration, movie_timescale) as u32);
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

    fn edits(&self, movie_timescale: u32, duration: u64) -> Vec<u8> {
        let list = full(b"elst", 0, 0, |bytes| {
            let delayed = !self.delay.is_zero();
            bytes.u32(1 + u32::from(delayed));
            if delayed {
                bytes.u32(ticks(self.delay, movie_timescale) as u32);
                bytes.u32(u32::MAX);
                bytes.u32(0x0001_0000);
            }
            bytes.u32(self.edited_duration(duration, movie_timescale) as u32);
            bytes.u32(self.media_start as u32);
            bytes.u32(0x0001_0000);
        });
        container(b"edts", [list])
    }

    fn media_header(&self, duration: u64) -> Vec<u8> {
        full(b"mdhd", 0, 0, |bytes| {
            bytes.zeros(8);
            bytes.u32(self.timescale);
            bytes.u32(duration as u32);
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

    fn information(&self, tables: Vec<Vec<u8>>) -> Vec<u8> {
        let media_header = match self.media {
            Media::Video { .. } => full(b"vmhd", 0, 1, |bytes| bytes.zeros(8)),
            Media::Audio => full(b"smhd", 0, 0, |bytes| bytes.zeros(4)),
        };
        let references = full(b"dref", 0, 0, |bytes| {
            bytes.u32(1);
            bytes.extend_from_slice(&full(b"url ", 0, 1, |_| {}));
        });
        let descriptions = full(b"stsd", 0, 0, |bytes| {
            bytes.u32(1);
            bytes.extend_from_slice(&self.entry);
        });
        container(
            b"minf",
            [
                media_header,
                container(b"dinf", [references]),
                container(b"stbl", std::iter::once(descriptions).chain(tables)),
            ],
        )
    }
}

pub fn ticks(duration: Duration, timescale: u32) -> u64 {
    (duration.as_nanos() * u128::from(timescale) / 1_000_000_000) as u64
}

pub fn frame_durations(times: &[Duration], start: Duration, end: Duration) -> Vec<u32> {
    let position = |time: Duration| ticks(time - start, VIDEO_TIMESCALE);
    times
        .iter()
        .zip(times.iter().skip(1).chain(std::iter::once(&end)))
        .map(|(current, next)| position(*next).saturating_sub(position(*current)).max(1) as u32)
        .collect()
}
