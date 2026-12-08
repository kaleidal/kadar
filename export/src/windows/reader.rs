use std::{collections::HashMap, path::Path};

use anyhow::{Context, Result, bail, ensure};
use windows::{
    Win32::{
        Foundation::SIZE, Media::MediaFoundation::*, System::Com::StructuredStorage::PROPVARIANT,
    },
    core::{GUID, HSTRING},
};

use super::{attributes, device::Device};
use crate::preview::windows::streams;
use crate::{AUDIO_RATE, Track};

/// The decoder hands over frames padded past the picture, so `frame` is what
/// a sample holds and `visible` the part of it that's the clip.
pub struct VideoFormat {
    pub frame: (u32, u32),
    pub visible: MFVideoArea,
    pub framerate: (u32, u32),
}

impl VideoFormat {
    pub fn size(&self) -> (u32, u32) {
        (self.visible.Area.cx as u32, self.visible.Area.cy as u32)
    }
}

pub enum Read {
    Video(IMFSample, i64, i64),
    Audio(usize, Vec<f32>, i64),
    Ended(Option<usize>),
    Done,
}

pub struct Reader {
    reader: IMFSourceReader,
    video: u32,
    audio: HashMap<u32, Audio>,
    open: usize,
}

struct Audio {
    index: usize,
    channels: usize,
}

impl Reader {
    pub fn open(path: &Path, device: &Device, tracks: &[Track]) -> Result<Self> {
        let reader = unsafe {
            let attributes = attributes(2)?;
            attributes.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, &device.manager)?;
            attributes.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            MFCreateSourceReaderFromURL(&HSTRING::from(path.as_os_str()), &attributes)?
        };
        unsafe { reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false) }?;

        let video = *streams(&reader, MFMediaType_Video)?
            .first()
            .context("the clip has no video")?;
        select(&reader, video, MFMediaType_Video, MFVideoFormat_NV12)?;
        let mut audio = HashMap::new();
        for (index, stream) in streams(&reader, MFMediaType_Audio)?.into_iter().enumerate() {
            if tracks.iter().any(|track| track.index == index) {
                select(&reader, stream, MFMediaType_Audio, MFAudioFormat_Float)?;
                audio.insert(
                    stream,
                    Audio {
                        index,
                        channels: channels(&reader, stream)?,
                    },
                );
            }
        }
        let open = audio.len() + 1;
        Ok(Self {
            reader,
            video,
            audio,
            open,
        })
    }

    pub fn video_format(&self) -> Result<VideoFormat> {
        let native = unsafe { self.reader.GetNativeMediaType(self.video, 0) }?;
        let decoded = unsafe { self.reader.GetCurrentMediaType(self.video) }?;
        let frame = split(unsafe { decoded.GetUINT64(&MF_MT_FRAME_SIZE) }?);
        let mut visible = aperture(&decoded)
            .or_else(|| aperture(&native))
            .unwrap_or(MFVideoArea {
                Area: SIZE {
                    cx: frame.0 as i32,
                    cy: frame.1 as i32,
                },
                ..Default::default()
            });
        visible.Area.cx &= !1;
        visible.Area.cy &= !1;
        Ok(VideoFormat {
            frame,
            visible,
            framerate: split(unsafe { native.GetUINT64(&MF_MT_FRAME_RATE) }?),
        })
    }

    pub fn seek(&self, at: i64) -> Result<()> {
        unsafe {
            self.reader
                .SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(at))
        }?;
        Ok(())
    }

    pub fn next(&mut self) -> Result<Read> {
        if self.open == 0 {
            return Ok(Read::Done);
        }
        let mut stream = 0;
        let mut flags = 0;
        let mut time = 0;
        let mut sample = None;
        unsafe {
            self.reader.ReadSample(
                MF_SOURCE_READER_ANY_STREAM.0 as u32,
                0,
                Some(&mut stream),
                Some(&mut flags),
                Some(&mut time),
                Some(&mut sample),
            )
        }?;
        if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0
            && let Some(audio) = self.audio.get_mut(&stream)
        {
            audio.channels = channels(&self.reader, stream)?;
        }
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            self.open -= 1;
            return Ok(Read::Ended(
                self.audio.get(&stream).map(|audio| audio.index),
            ));
        }
        let Some(sample) = sample else {
            return self.next();
        };
        if stream == self.video {
            let duration = unsafe { sample.GetSampleDuration() }?;
            return Ok(Read::Video(sample, time, duration));
        }
        let audio = &self.audio[&stream];
        Ok(Read::Audio(
            audio.index,
            stereo(&sample, audio.channels)?,
            time,
        ))
    }

    pub fn close_video(&mut self) -> Result<()> {
        self.close(self.video)
    }

    pub fn close_audio(&mut self, index: usize) -> Result<()> {
        let stream = self
            .audio
            .iter()
            .find_map(|(stream, audio)| (audio.index == index).then_some(*stream))
            .context("that audio track isn't being read")?;
        self.audio.remove(&stream);
        self.close(stream)
    }

    fn close(&mut self, stream: u32) -> Result<()> {
        unsafe { self.reader.SetStreamSelection(stream, false) }?;
        self.open -= 1;
        Ok(())
    }
}

fn select(reader: &IMFSourceReader, stream: u32, major: GUID, subtype: GUID) -> Result<()> {
    unsafe {
        let wanted = MFCreateMediaType()?;
        wanted.SetGUID(&MF_MT_MAJOR_TYPE, &major)?;
        wanted.SetGUID(&MF_MT_SUBTYPE, &subtype)?;
        reader.SetCurrentMediaType(stream, None, &wanted)?;
        reader.SetStreamSelection(stream, true)?;
    }
    Ok(())
}

fn aperture(kind: &IMFMediaType) -> Option<MFVideoArea> {
    let mut area = MFVideoArea::default();
    let bytes = unsafe {
        std::slice::from_raw_parts_mut((&raw mut area).cast::<u8>(), size_of::<MFVideoArea>())
    };
    unsafe { kind.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, bytes, None) }.ok()?;
    (area.Area.cx > 0 && area.Area.cy > 0).then_some(area)
}

fn channels(reader: &IMFSourceReader, stream: u32) -> Result<usize> {
    let current = unsafe { reader.GetCurrentMediaType(stream) }?;
    let rate = unsafe { current.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND) }?;
    ensure!(rate == AUDIO_RATE, "Kadar can't export {rate} Hz audio");
    match unsafe { current.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS) }? {
        channels @ (1 | 2) => Ok(channels as usize),
        channels => bail!("Kadar can't export audio with {channels} channels"),
    }
}

fn stereo(sample: &IMFSample, channels: usize) -> Result<Vec<f32>> {
    let buffer = unsafe { sample.ConvertToContiguousBuffer() }?;
    let mut data = std::ptr::null_mut();
    let mut length = 0;
    unsafe { buffer.Lock(&mut data, None, Some(&mut length)) }?;
    let samples = unsafe {
        std::slice::from_raw_parts(data.cast::<f32>(), length as usize / size_of::<f32>())
    };
    let stereo = match channels {
        1 => samples
            .iter()
            .flat_map(|&sample| [sample, sample])
            .collect(),
        _ => samples.to_vec(),
    };
    unsafe { buffer.Unlock() }?;
    Ok(stereo)
}

fn split(packed: u64) -> (u32, u32) {
    ((packed >> 32) as u32, packed as u32)
}
