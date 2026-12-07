use std::{path::Path, time::Duration};

use anyhow::{Context, Result, ensure};
use jpeg_encoder::ColorType;
use windows::{
    Win32::{Media::MediaFoundation::*, System::Com::StructuredStorage::PROPVARIANT},
    core::{GUID, Interface},
};

use super::{Startup, attributes, duration, gpu, open, pack, streams, ticks};
use crate::preview::{Filmstrip, KEYFRAME_SPACING, frame_count, frame_width, sprite::Sprite};

pub fn filmstrip(source: &Path, height: u32, every: Duration) -> Result<Filmstrip> {
    let _startup = Startup::new()?;
    let manager = gpu()?;
    let reader = unsafe {
        let attributes = attributes(4)?;
        attributes.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, &manager)?;
        attributes.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
        attributes.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
        attributes.SetUINT32(&MF_LOW_LATENCY, 1)?;
        open(source, &attributes)?
    };
    let stream = *streams(&reader, MFMediaType_Video)?
        .first()
        .context("the clip has no video")?;
    let native = unsafe { reader.GetNativeMediaType(stream, 0) }?;
    let size = unsafe { native.GetUINT64(&MF_MT_FRAME_SIZE) }?;
    let width = frame_width(height, (size >> 32) as u32, size as u32);
    unsafe {
        let scaled = MFCreateMediaType()?;
        scaled.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        scaled.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        scaled.SetUINT64(&MF_MT_FRAME_SIZE, pack(width, height))?;
        scaled.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
        reader.SetCurrentMediaType(stream, None, &scaled)?;
        reader.SetStreamSelection(stream, true)?;
    }

    let length = duration(&reader)?;
    let last = length.saturating_sub(Duration::from_millis(1));
    let frames = frame_count(length, every);
    let mut sprite = Sprite::new(frames, width, height, ColorType::Bgra)?;
    for index in 0..frames {
        let target = (every * index + KEYFRAME_SPACING / 2).min(last);
        let sought = unsafe {
            reader.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(ticks(target)))
        };
        if let Err(error) = &sought
            && error.code() == MF_E_INVALID_POSITION
            && index > 0
        {
            sprite.repeat(index - 1, index..frames);
            break;
        }
        sought?;
        let Some(sample) = next(&reader, stream)? else {
            ensure!(index > 0, "the clip has no frames");
            sprite.repeat(index - 1, index..frames);
            break;
        };
        let buffer = unsafe { sample.GetBufferByIndex(0) }?.cast::<IMF2DBuffer>()?;
        let mut scanline = std::ptr::null_mut();
        let mut pitch = 0;
        unsafe { buffer.Lock2D(&mut scanline, &mut pitch) }?;
        let plane =
            unsafe { std::slice::from_raw_parts(scanline, pitch as usize * height as usize) };
        sprite.place(index, plane, pitch as usize);
        unsafe { buffer.Unlock2D() }?;
    }
    sprite.encode(every)
}

fn next(reader: &IMFSourceReader, stream: u32) -> Result<Option<IMFSample>> {
    loop {
        let mut flags = 0;
        let mut sample = None;
        unsafe { reader.ReadSample(stream, 0, None, Some(&mut flags), None, Some(&mut sample)) }?;
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            return Ok(None);
        }
        if sample.is_some() {
            return Ok(sample);
        }
    }
}
