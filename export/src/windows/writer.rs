use std::path::Path;

use anyhow::{Context, Result};
use windows::{
    Win32::Media::MediaFoundation::*,
    core::{GUID, HSTRING},
};

use super::{TICKS_PER_SECOND, attributes, device::Device, reader::VideoFormat};
use crate::{AUDIO_BITRATE, AUDIO_CHANNELS, AUDIO_RATE, KEYFRAME_SECONDS, Quality};

const AUDIO_BITS: u32 = 16;
const AAC_LOW_COMPLEXITY: u32 = 0x29;

pub struct Writer {
    writer: IMFSinkWriter,
    video: u32,
    audio: Option<u32>,
    written: i64,
}

impl Writer {
    pub fn create(
        path: &Path,
        device: &Device,
        format: &VideoFormat,
        quality: Quality,
        audio: bool,
    ) -> Result<Self> {
        let writer = unsafe {
            let attributes = attributes(4)?;
            attributes.SetUnknown(&MF_SINK_WRITER_D3D_MANAGER, &device.manager)?;
            attributes.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            attributes.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 1)?;
            // The index goes last here and is moved first afterwards; Media
            // Foundation's own MF_MPEG4SINK_MOOV_BEFORE_MDAT fails to finish
            // the file, or garbles it when given one it can read back.
            attributes.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
            MFCreateSinkWriterFromURL(&HSTRING::from(path.as_os_str()), None, &attributes)
                .context("the file can't be created")?
        };
        let video = video_stream(&writer, format, quality).context("the video encoder refused")?;
        let audio = audio
            .then(|| audio_stream(&writer))
            .transpose()
            .context("the audio encoder refused")?;
        Ok(Self {
            writer,
            video,
            audio,
            written: 0,
        })
    }

    pub fn begin(&self) -> Result<()> {
        unsafe { self.writer.BeginWriting() }?;
        Ok(())
    }

    pub fn video(&self, sample: &IMFSample, time: i64, duration: i64) -> Result<()> {
        unsafe {
            sample.SetSampleTime(time)?;
            sample.SetSampleDuration(duration)?;
            self.writer.WriteSample(self.video, sample)?;
        }
        Ok(())
    }

    pub fn audio(&mut self, interleaved: &[i16]) -> Result<()> {
        let stream = self.audio.context("this export has no audio")?;
        let bytes = size_of_val(interleaved);
        let frames = (interleaved.len() / AUDIO_CHANNELS as usize) as i64;
        unsafe {
            let buffer = MFCreateMemoryBuffer(bytes as u32)?;
            let mut data = std::ptr::null_mut();
            buffer.Lock(&mut data, None, None)?;
            std::ptr::copy_nonoverlapping(interleaved.as_ptr().cast::<u8>(), data, bytes);
            buffer.Unlock()?;
            buffer.SetCurrentLength(bytes as u32)?;
            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(self.ticks(self.written))?;
            sample
                .SetSampleDuration(self.ticks(self.written + frames) - self.ticks(self.written))?;
            self.writer.WriteSample(stream, &sample)?;
        }
        self.written += frames;
        Ok(())
    }

    pub fn finish(&self) -> Result<()> {
        unsafe { self.writer.Finalize() }?;
        Ok(())
    }

    fn ticks(&self, frames: i64) -> i64 {
        frames * TICKS_PER_SECOND / i64::from(AUDIO_RATE)
    }
}

fn video_stream(writer: &IMFSinkWriter, format: &VideoFormat, quality: Quality) -> Result<u32> {
    let (numerator, denominator) = format.framerate;
    let framerate = f64::from(numerator) / f64::from(denominator);
    let bitrate = quality.bitrate(format.width, format.height, framerate);
    unsafe {
        let output = video_type(format, MFVideoFormat_H264)?;
        output.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
        output.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
        let stream = writer.AddStream(&output)?;

        let encoding = attributes(4)?;
        encoding.SetUINT32(
            &CODECAPI_AVEncCommonRateControlMode,
            eAVEncCommonRateControlMode_PeakConstrainedVBR.0 as u32,
        )?;
        encoding.SetUINT32(&CODECAPI_AVEncCommonMeanBitRate, bitrate)?;
        encoding.SetUINT32(&CODECAPI_AVEncCommonMaxBitRate, bitrate / 2 * 3)?;
        encoding.SetUINT32(
            &CODECAPI_AVEncMPVGOPSize,
            (framerate * KEYFRAME_SECONDS).round() as u32,
        )?;
        writer.SetInputMediaType(stream, &video_type(format, MFVideoFormat_NV12)?, &encoding)?;
        Ok(stream)
    }
}

fn video_type(format: &VideoFormat, subtype: GUID) -> Result<IMFMediaType> {
    let (numerator, denominator) = format.framerate;
    unsafe {
        let kind = MFCreateMediaType()?;
        kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        kind.SetGUID(&MF_MT_SUBTYPE, &subtype)?;
        kind.SetUINT64(&MF_MT_FRAME_SIZE, pack(format.width, format.height))?;
        kind.SetUINT64(&MF_MT_FRAME_RATE, pack(numerator, denominator))?;
        kind.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
        kind.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        Ok(kind)
    }
}

fn audio_stream(writer: &IMFSinkWriter) -> Result<u32> {
    unsafe {
        let output = audio_type(MFAudioFormat_AAC)?;
        output.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, AUDIO_BITRATE / 8)?;
        output.SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, 0)?;
        output.SetUINT32(
            &MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION,
            AAC_LOW_COMPLEXITY,
        )?;
        let stream = writer.AddStream(&output)?;

        let input = audio_type(MFAudioFormat_PCM)?;
        let block = AUDIO_CHANNELS * AUDIO_BITS / 8;
        input.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, block)?;
        input.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, block * AUDIO_RATE)?;
        writer.SetInputMediaType(stream, &input, None)?;
        Ok(stream)
    }
}

fn audio_type(subtype: GUID) -> Result<IMFMediaType> {
    unsafe {
        let kind = MFCreateMediaType()?;
        kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        kind.SetGUID(&MF_MT_SUBTYPE, &subtype)?;
        kind.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, AUDIO_RATE)?;
        kind.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, AUDIO_CHANNELS)?;
        kind.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, AUDIO_BITS)?;
        Ok(kind)
    }
}

fn pack(high: u32, low: u32) -> u64 {
    (u64::from(high) << 32) | u64::from(low)
}
