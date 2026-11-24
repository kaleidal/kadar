use std::{collections::HashMap, path::Path};

use anyhow::{Context, Result, bail, ensure};
use windows::{
    Win32::{Media::MediaFoundation::*, System::Com::StructuredStorage::PROPVARIANT},
    core::{GUID, HSTRING},
};

use super::{attributes, device::Device};
use crate::{AUDIO_RATE, Track};

pub struct VideoFormat {
    pub width: u32,
    pub height: u32,
    pub framerate: (u32, u32),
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

        let mut video = None;
        let mut audio = HashMap::new();
        let mut ordinal = 0;
        for stream in 0.. {
            let native = match unsafe { reader.GetNativeMediaType(stream, 0) } {
                Ok(native) => native,
                Err(error) if error.code() == MF_E_INVALIDSTREAMNUMBER => break,
                Err(error) => return Err(error.into()),
            };
            match unsafe { native.GetMajorType() }? {
                kind if kind == MFMediaType_Video && video.is_none() => {
                    select(&reader, stream, MFMediaType_Video, MFVideoFormat_NV12)?;
                    video = Some(stream);
                }
                kind if kind == MFMediaType_Audio => {
                    if tracks.iter().any(|track| track.index == ordinal) {
                        select(&reader, stream, MFMediaType_Audio, MFAudioFormat_Float)?;
                        audio.insert(
                            stream,
                            Audio {
                                index: ordinal,
                                channels: channels(&reader, stream)?,
                            },
                        );
                    }
                    ordinal += 1;
                }
                _ => {}
            }
        }
        let open = audio.len() + 1;
        Ok(Self {
            reader,
            video: video.context("the clip has no video")?,
            audio,
            open,
        })
    }

    pub fn video_format(&self) -> Result<VideoFormat> {
        let native = unsafe { self.reader.GetNativeMediaType(self.video, 0) }?;
        let (width, height) = split(unsafe { native.GetUINT64(&MF_MT_FRAME_SIZE) }?);
        let framerate = split(unsafe { native.GetUINT64(&MF_MT_FRAME_RATE) }?);
        Ok(VideoFormat {
            width,
            height,
            framerate,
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
