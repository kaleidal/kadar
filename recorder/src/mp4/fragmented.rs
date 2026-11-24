use std::{
    fs::File,
    io::{Seek, SeekFrom, Write},
    path::PathBuf,
    time::Duration,
};

use anyhow::Result;

use super::{
    MOVIE_TIMESCALE,
    atom::{Put, atom, container, full},
    file_type, movie, tables,
    track::{Track, frame_durations},
};
use crate::encode::{
    Audio, Packet, Settings,
    opus::{FRAME_DURATION, FRAME_SAMPLES},
};

const FRAGMENT: Duration = Duration::from_secs(1);
const LONGEST_FRAGMENT: Duration = Duration::from_secs(2);
const SYNC_SAMPLE: u32 = 0x0200_0000;
const DEPENDENT_SAMPLE: u32 = 0x0101_0000;
const BASE_IS_MOOF: u32 = 0x02_0000;
const DEFAULT_DURATION: u32 = 0x08;
const DATA_OFFSET: u32 = 0x001;
const SAMPLE_DURATION: u32 = 0x100;
const SAMPLE_SIZE: u32 = 0x200;
const SAMPLE_FLAGS: u32 = 0x400;

struct Source {
    format: Audio,
    packets: Vec<Packet>,
    track: Option<usize>,
}

struct Stream {
    track: Track,
    duration: u64,
}

struct Output {
    file: File,
    movie: u64,
    position: u64,
    streams: Vec<Stream>,
    sequence: u32,
    seeks: Vec<(u64, u64)>,
    buffer: Vec<u8>,
}

struct Run {
    track: usize,
    packets: Vec<Packet>,
    durations: Vec<u32>,
    sizes: Vec<u32>,
}

pub struct Writer {
    path: PathBuf,
    video: Settings,
    start: Option<Duration>,
    frames: Vec<Packet>,
    sources: Vec<Source>,
    output: Option<Output>,
}

impl Writer {
    pub fn new(path: PathBuf, video: Settings, audio: &[Audio]) -> Self {
        let mut writer = Self {
            path,
            video,
            start: None,
            frames: Vec::new(),
            sources: Vec::new(),
            output: None,
        };
        audio.iter().for_each(|format| writer.add_audio(*format));
        writer
    }

    pub fn add_audio(&mut self, format: Audio) {
        self.sources.push(Source {
            format,
            packets: Vec::new(),
            track: None,
        });
    }

    pub fn is_empty(&self) -> bool {
        self.start.is_none()
    }

    pub fn push_frame(&mut self, packet: Packet) -> Result<()> {
        match self.frames.first() {
            None if !packet.keyframe => return Ok(()),
            None => {
                self.start = Some(packet.pts);
                for source in &mut self.sources {
                    source
                        .packets
                        .retain(|older| older.pts + FRAME_DURATION > packet.pts);
                }
            }
            Some(first) => {
                let span = packet.pts.saturating_sub(first.pts);
                if (packet.keyframe && span >= FRAGMENT) || span >= LONGEST_FRAGMENT {
                    self.flush(Some(packet.pts))?;
                }
            }
        }
        self.frames.push(packet);
        Ok(())
    }

    pub fn push_audio(&mut self, source: usize, packet: Packet) -> Result<()> {
        let start = self.start;
        let written = self.output.is_some();
        let source = &mut self.sources[source];
        let Some(start) = start else {
            let recent = packet.pts.saturating_sub(FRAGMENT);
            source.packets.retain(|older| older.pts >= recent);
            source.packets.push(packet);
            return Ok(());
        };
        if (written && source.track.is_none()) || packet.pts + FRAME_DURATION <= start {
            return Ok(());
        }
        source.packets.push(packet);
        if source.packets[source.packets.len() - 1].pts - source.packets[0].pts >= LONGEST_FRAGMENT
        {
            self.flush(None)?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<()> {
        let end =
            self.frames[self.frames.len() - 1].pts + Duration::from_secs(1) / self.video.framerate;
        self.flush(Some(end))?;
        let output = self.output.as_mut().expect("the header was just written");
        let index = output.index();
        output.file.write_all(&index)?;
        Ok(())
    }

    fn flush(&mut self, end: Option<Duration>) -> Result<()> {
        if self.output.is_none() {
            self.output = Some(self.open()?);
        }
        let output = self.output.as_mut().expect("the header was just written");
        let mut runs = Vec::new();
        if let Some(end) = end {
            let frames = std::mem::take(&mut self.frames);
            let times: Vec<Duration> = frames.iter().map(|frame| frame.pts).collect();
            runs.push(output.run(0, frames, frame_durations(&times, times[0], end)));
        }
        for source in &mut self.sources {
            if let Some(track) = source.track
                && !source.packets.is_empty()
            {
                runs.push(output.run(track, std::mem::take(&mut source.packets), Vec::new()));
            }
        }
        output.write(&runs)
    }

    fn open(&mut self) -> Result<Output> {
        let start = self.frames[0].pts;
        let mut streams = vec![Stream {
            track: Track::video(&self.video, &self.frames[0].data)?,
            duration: 0,
        }];
        for source in &mut self.sources {
            if let Some(first) = source.packets.first() {
                source.track = Some(streams.len());
                streams.push(Stream {
                    track: Track::audio(&source.format, first.pts, start),
                    duration: 0,
                });
            }
        }
        let mut file = File::create(&self.path)?;
        let file_type = file_type();
        file.write_all(&file_type)?;
        let mut output = Output {
            file,
            movie: file_type.len() as u64,
            position: file_type.len() as u64,
            streams,
            sequence: 0,
            seeks: Vec::new(),
            buffer: Vec::new(),
        };
        let movie = output.movie();
        output.file.write_all(&movie)?;
        output.position += movie.len() as u64;
        Ok(output)
    }
}

impl Output {
    fn run(&self, track: usize, packets: Vec<Packet>, durations: Vec<u32>) -> Run {
        let stream = &self.streams[track].track;
        let sizes = packets
            .iter()
            .map(|packet| stream.sample_size(&packet.data))
            .collect();
        Run {
            track,
            packets,
            durations,
            sizes,
        }
    }

    fn write(&mut self, runs: &[Run]) -> Result<()> {
        self.sequence += 1;
        let moof_size = self.fragment(runs, &vec![0; runs.len()]).len() as u32;
        let mut offset = moof_size + 8;
        let offsets: Vec<u32> = runs
            .iter()
            .map(|run| {
                let at = offset;
                offset += run.sizes.iter().sum::<u32>();
                at
            })
            .collect();
        let mut buffer = std::mem::take(&mut self.buffer);
        buffer.clear();
        buffer.extend_from_slice(&self.fragment(runs, &offsets));
        buffer.u32(offset - moof_size);
        buffer.extend_from_slice(b"mdat");
        for run in runs {
            let track = &self.streams[run.track].track;
            for packet in &run.packets {
                track.write_sample(&packet.data, &mut buffer)?;
            }
        }
        if let Some(run) = runs.first()
            && run.track == 0
            && run.packets[0].keyframe
        {
            self.seeks.push((self.streams[0].duration, self.position));
        }
        self.file.write_all(&buffer)?;
        self.position += buffer.len() as u64;
        self.buffer = buffer;
        for run in runs {
            self.streams[run.track].duration += if run.track == 0 {
                run.durations.iter().copied().map(u64::from).sum()
            } else {
                (run.packets.len() * FRAME_SAMPLES) as u64
            };
        }
        let movie = self.movie();
        self.file.seek(SeekFrom::Start(self.movie))?;
        self.file.write_all(&movie)?;
        self.file.seek(SeekFrom::Start(self.position))?;
        Ok(())
    }

    fn fragment(&self, runs: &[Run], offsets: &[u32]) -> Vec<u8> {
        let header = full(b"mfhd", 0, 0, |bytes| bytes.u32(self.sequence));
        let trafs = runs
            .iter()
            .zip(offsets)
            .map(|(run, offset)| run.atom(self.streams[run.track].duration, *offset));
        container(b"moof", std::iter::once(header).chain(trafs))
    }

    fn movie(&self) -> Vec<u8> {
        let duration = self
            .streams
            .iter()
            .map(|stream| {
                stream
                    .track
                    .movie_duration(stream.duration, MOVIE_TIMESCALE)
            })
            .max()
            .unwrap_or(0);
        let traks = self.streams.iter().enumerate().map(|(index, stream)| {
            stream.track.atom(
                index as u32 + 1,
                MOVIE_TIMESCALE,
                stream.duration,
                tables(&[], None, &[], &[]),
            )
        });
        let extends = container(
            b"mvex",
            (0..self.streams.len()).map(|index| {
                full(b"trex", 0, 0, |bytes| {
                    bytes.u32(index as u32 + 1);
                    bytes.u32(1);
                    bytes.zeros(12);
                })
            }),
        );
        movie(
            duration,
            self.streams.len(),
            traks.chain(std::iter::once(extends)),
        )
    }

    fn index(&self) -> Vec<u8> {
        let table = full(b"tfra", 1, 0, |bytes| {
            bytes.u32(1);
            bytes.u32(0);
            bytes.u32(self.seeks.len() as u32);
            for &(time, offset) in &self.seeks {
                bytes.u64(time);
                bytes.u64(offset);
                bytes.extend_from_slice(&[1, 1, 1]);
            }
        });
        let size = (8 + table.len() + 16) as u32;
        container(
            b"mfra",
            [table, full(b"mfro", 0, 0, |bytes| bytes.u32(size))],
        )
    }
}

impl Run {
    fn atom(&self, decoded: u64, offset: u32) -> Vec<u8> {
        let video = self.track == 0;
        let header = full(
            b"tfhd",
            0,
            BASE_IS_MOOF | if video { 0 } else { DEFAULT_DURATION },
            |bytes| {
                bytes.u32(self.track as u32 + 1);
                if !video {
                    bytes.u32(FRAME_SAMPLES as u32);
                }
            },
        );
        let time = full(b"tfdt", 1, 0, |bytes| bytes.u64(decoded));
        let flags = DATA_OFFSET
            | SAMPLE_SIZE
            | if video {
                SAMPLE_DURATION | SAMPLE_FLAGS
            } else {
                0
            };
        let samples = full(b"trun", 0, flags, |bytes| {
            bytes.u32(self.packets.len() as u32);
            bytes.u32(offset);
            for (index, (packet, size)) in self.packets.iter().zip(&self.sizes).enumerate() {
                if video {
                    bytes.u32(self.durations[index]);
                }
                bytes.u32(*size);
                if video {
                    bytes.u32(if packet.keyframe {
                        SYNC_SAMPLE
                    } else {
                        DEPENDENT_SAMPLE
                    });
                }
            }
        });
        atom(b"traf", |bytes| {
            for child in [header, time, samples] {
                bytes.extend_from_slice(&child);
            }
        })
    }
}
