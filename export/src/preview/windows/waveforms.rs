use std::{collections::HashMap, path::Path};

use anyhow::Result;
use windows::Win32::Media::MediaFoundation::*;

use super::{Startup, attributes, duration, from_ticks, open, streams};
use crate::preview::peaks::Peaks;

struct Track {
    peaks: Peaks,
    rate: u32,
    channels: usize,
}

pub fn waveforms(source: &Path, per_second: u32) -> Result<Vec<Vec<u8>>> {
    let _startup = Startup::new()?;
    let reader = open(source, &attributes(0)?)?;
    let audio = streams(&reader, MFMediaType_Audio)?;
    let mut tracks = HashMap::new();
    for &stream in &audio {
        unsafe {
            let float = MFCreateMediaType()?;
            float.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            float.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
            reader.SetCurrentMediaType(stream, None, &float)?;
            reader.SetStreamSelection(stream, true)?;
        }
        tracks.insert(stream, track(&reader, stream, Peaks::new(per_second))?);
    }

    let mut open = tracks.len();
    while open > 0 {
        let mut stream = 0;
        let mut flags = 0;
        let mut time = 0;
        let mut sample = None;
        unsafe {
            reader.ReadSample(
                MF_SOURCE_READER_ANY_STREAM.0 as u32,
                0,
                Some(&mut stream),
                Some(&mut flags),
                Some(&mut time),
                Some(&mut sample),
            )
        }?;
        if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
            let peaks = tracks.remove(&stream).expect("only audio is read").peaks;
            tracks.insert(stream, track(&reader, stream, peaks)?);
        }
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            open -= 1;
            continue;
        }
        let Some(sample) = sample else {
            continue;
        };
        let track = tracks.get_mut(&stream).expect("only audio is read");
        let buffer = unsafe { sample.ConvertToContiguousBuffer() }?;
        let mut data = std::ptr::null_mut();
        let mut length = 0;
        unsafe { buffer.Lock(&mut data, None, Some(&mut length)) }?;
        let samples = unsafe {
            std::slice::from_raw_parts(data.cast::<f32>(), length as usize / size_of::<f32>())
        };
        track.peaks.add(
            from_ticks(time.max(0) as u64),
            track.rate,
            track.channels,
            samples,
        );
        unsafe { buffer.Unlock() }?;
    }

    let duration = duration(&reader)?;
    Ok(audio
        .iter()
        .map(|stream| {
            tracks
                .get_mut(stream)
                .expect("every audio stream is read")
                .peaks
                .finish(duration)
        })
        .collect())
}

fn track(reader: &IMFSourceReader, stream: u32, peaks: Peaks) -> Result<Track> {
    let current = unsafe { reader.GetCurrentMediaType(stream) }?;
    Ok(Track {
        peaks,
        rate: unsafe { current.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND) }?,
        channels: unsafe { current.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS) }? as usize,
    })
}
