use std::mem::ManuallyDrop;

use anyhow::{Context, Result};
use windows::{
    Win32::{
        Graphics::Direct3D11::ID3D11Device,
        Media::MediaFoundation::*,
        System::{Com::CoTaskMemFree, Variant::VARIANT},
    },
    core::Interface,
};

use crate::encode::Settings;

const STREAM: u32 = 0;

pub enum Output {
    Sample(IMFSample),
    NeedsInput,
}

pub struct Transform {
    inner: IMFTransform,
    codec: Option<ICodecAPI>,
    pub events: Option<IMFMediaEventGenerator>,
    output: MFT_OUTPUT_STREAM_INFO,
    _manager: Option<IMFDXGIDeviceManager>,
}

impl Transform {
    pub fn open(device: &ID3D11Device, settings: &Settings) -> Result<Self> {
        let hardware = activate(MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER)
            .and_then(|transform| Self::configure(transform, Some(device), settings));
        match hardware {
            Ok(transform) => Ok(transform),
            Err(_) => Self::configure(
                activate(MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER)?,
                None,
                settings,
            ),
        }
    }

    fn configure(
        inner: IMFTransform,
        device: Option<&ID3D11Device>,
        settings: &Settings,
    ) -> Result<Self> {
        let attributes = unsafe { inner.GetAttributes() }?;
        let asynchronous =
            unsafe { attributes.GetUINT32(&MF_TRANSFORM_ASYNC) }.is_ok_and(|value| value != 0);
        let mut manager = None;
        if let Some(device) = device {
            if asynchronous {
                unsafe { attributes.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1) }?;
            }
            let mut token = 0;
            let mut created = None;
            unsafe { MFCreateDXGIDeviceManager(&mut token, &mut created) }?;
            let created = created.context("Media Foundation has no device manager")?;
            unsafe { created.ResetDevice(device, token) }?;
            unsafe {
                inner.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, created.as_raw() as usize)
            }?;
            manager = Some(created);
        }
        let codec = inner.cast::<ICodecAPI>().ok();
        if let Some(codec) = &codec {
            tune(codec, settings);
        }
        unsafe { inner.SetOutputType(STREAM, &media_type(&MFVideoFormat_H264, settings)?, 0) }?;
        unsafe { inner.SetInputType(STREAM, &media_type(&MFVideoFormat_NV12, settings)?, 0) }?;
        let output = unsafe { inner.GetOutputStreamInfo(STREAM) }?;
        unsafe {
            inner.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            inner.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
        }
        let events = asynchronous.then(|| inner.cast()).transpose()?;
        Ok(Self {
            inner,
            codec,
            events,
            output,
            _manager: manager,
        })
    }

    /// Asks for the next frame to be a keyframe, which encoders that ignore
    /// the requested keyframe interval still honour.
    pub fn force_keyframe(&self) {
        if let Some(codec) = &self.codec {
            let _ =
                unsafe { codec.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &VARIANT::from(1u32)) };
        }
    }

    pub fn input(&self, sample: &IMFSample) -> windows::core::Result<()> {
        unsafe { self.inner.ProcessInput(STREAM, sample, 0) }
    }

    pub fn output(&self) -> Result<Output> {
        loop {
            let provided = self.output.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 != 0;
            let sample = if provided {
                None
            } else {
                let sample = unsafe { MFCreateSample() }?;
                unsafe { sample.AddBuffer(&MFCreateMemoryBuffer(self.output.cbSize)?) }?;
                Some(sample)
            };
            let mut buffers = [MFT_OUTPUT_DATA_BUFFER {
                dwStreamID: STREAM,
                pSample: ManuallyDrop::new(sample),
                dwStatus: 0,
                pEvents: ManuallyDrop::new(None),
            }];
            let mut status = 0;
            let result = unsafe { self.inner.ProcessOutput(0, &mut buffers, &mut status) };
            let [buffer] = buffers;
            drop(ManuallyDrop::into_inner(buffer.pEvents));
            let sample = ManuallyDrop::into_inner(buffer.pSample);
            match result {
                Ok(()) => {
                    return sample
                        .map(Output::Sample)
                        .context("the encoder returned no frame");
                }
                Err(error) if error.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => {
                    return Ok(Output::NeedsInput);
                }
                Err(error) if error.code() == MF_E_TRANSFORM_STREAM_CHANGE => unsafe {
                    let changed = self.inner.GetOutputAvailableType(STREAM, 0)?;
                    self.inner.SetOutputType(STREAM, &changed, 0)?;
                },
                Err(error) => return Err(error.into()),
            }
        }
    }

    pub fn sequence_header(&self) -> Result<Vec<u8>> {
        let current = unsafe { self.inner.GetOutputCurrentType(STREAM) }?;
        let size = unsafe { current.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER) }?;
        let mut header = vec![0; size as usize];
        unsafe { current.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut header, None) }?;
        Ok(header)
    }
}

impl Drop for Transform {
    fn drop(&mut self) {
        let _ = unsafe {
            self.inner
                .ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING, 0)
        };
        if let Some(events) = &self.events {
            let _ = unsafe {
                events
                    .cast::<IMFShutdown>()
                    .and_then(|shutdown| shutdown.Shutdown())
            };
        }
    }
}

fn activate(flags: MFT_ENUM_FLAG) -> Result<IMFTransform> {
    let input = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_NV12,
    };
    let output = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_H264,
    };
    let mut list = std::ptr::null_mut();
    let mut count = 0;
    unsafe {
        MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            flags,
            Some(&input),
            Some(&output),
            &mut list,
            &mut count,
        )
    }?;
    if list.is_null() {
        anyhow::bail!("there's no H.264 encoder");
    }
    let activates: Vec<IMFActivate> =
        unsafe { std::slice::from_raw_parts_mut(list, count as usize) }
            .iter_mut()
            .filter_map(Option::take)
            .collect();
    unsafe { CoTaskMemFree(Some(list.cast())) };
    activates
        .iter()
        .find_map(|activate| unsafe { activate.ActivateObject::<IMFTransform>() }.ok())
        .context("there's no H.264 encoder")
}

fn media_type(subtype: &windows::core::GUID, settings: &Settings) -> Result<IMFMediaType> {
    let media = unsafe { MFCreateMediaType() }?;
    unsafe {
        media.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        media.SetGUID(&MF_MT_SUBTYPE, subtype)?;
        media.SetUINT64(
            &MF_MT_FRAME_SIZE,
            (u64::from(settings.width) << 32) | u64::from(settings.height),
        )?;
        media.SetUINT64(&MF_MT_FRAME_RATE, (u64::from(settings.framerate) << 32) | 1)?;
        media.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)?;
        media.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        if *subtype == MFVideoFormat_H264 {
            media.SetUINT32(&MF_MT_AVG_BITRATE, settings.bitrate)?;
            media.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
        }
    }
    Ok(media)
}

fn tune(codec: &ICodecAPI, settings: &Settings) {
    let values = [
        (CODECAPI_AVLowLatencyMode, VARIANT::from(true)),
        (CODECAPI_AVEncMPVDefaultBPictureCount, VARIANT::from(0u32)),
        (CODECAPI_AVEncMPVGOPSize, VARIANT::from(settings.framerate)),
        (
            CODECAPI_AVEncCommonRateControlMode,
            VARIANT::from(eAVEncCommonRateControlMode_UnconstrainedVBR.0 as u32),
        ),
        (
            CODECAPI_AVEncCommonMeanBitRate,
            VARIANT::from(settings.bitrate),
        ),
    ];
    for (api, value) in values {
        let _ = unsafe { codec.SetValue(&api, &value) };
    }
}
