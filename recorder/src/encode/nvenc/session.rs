use std::{ffi::c_void, sync::Arc, time::Duration};

use anyhow::{Context, Result};

use super::{
    Device, Slot, Surface,
    api::{API_VERSION, Api, call, extended_struct_version, struct_version},
    guid, sys,
};
use crate::encode::{Codec, Packet, Settings};

pub struct Session {
    pub api: Api,
    pub handle: *mut c_void,
    pub device: Device,
}

unsafe impl Send for Session {}
unsafe impl Sync for Session {}

impl Session {
    pub fn open(api: Api, device: Device) -> Result<Self> {
        let mut open = sys::NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS {
            version: struct_version(1),
            deviceType: device.kind,
            device: device.pointer,
            apiVersion: API_VERSION,
            ..unsafe { std::mem::zeroed() }
        };
        let mut handle = std::ptr::null_mut();
        call!(api, nvEncOpenEncodeSessionEx(&mut open, &mut handle))?;
        Ok(Self {
            api,
            handle,
            device,
        })
    }

    pub fn codec(&self) -> Result<Codec> {
        let mut count = 0;
        call!(self.api, nvEncGetEncodeGUIDCount(self.handle, &mut count))?;
        let mut guids = vec![unsafe { std::mem::zeroed::<sys::GUID>() }; count as usize];
        call!(
            self.api,
            nvEncGetEncodeGUIDs(self.handle, guids.as_mut_ptr(), count, &mut count)
        )?;
        Codec::PREFERRED
            .iter()
            .copied()
            .find(|codec| {
                guids[..count as usize]
                    .iter()
                    .any(|supported| guid::same(supported, &codec_guid(*codec)))
            })
            .context("the GPU can't encode any video format Kadar records")
    }

    pub fn minimum_size(&self, codec: Codec) -> Result<(u32, u32)> {
        Ok((
            self.capability(codec, sys::NV_ENC_CAPS_WIDTH_MIN)?,
            self.capability(codec, sys::NV_ENC_CAPS_HEIGHT_MIN)?,
        ))
    }

    fn capability(&self, codec: Codec, capability: sys::NV_ENC_CAPS) -> Result<u32> {
        let mut query = sys::NV_ENC_CAPS_PARAM {
            version: struct_version(1),
            capsToQuery: capability,
            ..unsafe { std::mem::zeroed() }
        };
        let mut value = 0;
        call!(
            self.api,
            nvEncGetEncodeCaps(self.handle, codec_guid(codec), &mut query, &mut value)
        )?;
        Ok(value as u32)
    }

    pub fn initialize(&self, settings: &Settings) -> Result<()> {
        let codec = codec_guid(settings.codec);
        let mut preset = sys::NV_ENC_PRESET_CONFIG {
            version: extended_struct_version(5),
            presetCfg: sys::NV_ENC_CONFIG {
                version: extended_struct_version(9),
                ..unsafe { std::mem::zeroed() }
            },
            ..unsafe { std::mem::zeroed() }
        };
        call!(
            self.api,
            nvEncGetEncodePresetConfigEx(
                self.handle,
                codec,
                guid::PRESET_P5,
                sys::NV_ENC_TUNING_INFO_HIGH_QUALITY,
                &mut preset
            )
        )?;
        let mut config = preset.presetCfg;
        configure(&mut config, settings);
        let mut initialize = sys::NV_ENC_INITIALIZE_PARAMS {
            version: extended_struct_version(7),
            encodeGUID: codec,
            presetGUID: guid::PRESET_P5,
            encodeWidth: settings.width,
            encodeHeight: settings.height,
            darWidth: settings.width,
            darHeight: settings.height,
            maxEncodeWidth: settings.width,
            maxEncodeHeight: settings.height,
            frameRateNum: settings.framerate,
            frameRateDen: 1,
            enablePTD: 1,
            encodeConfig: &mut config,
            tuningInfo: sys::NV_ENC_TUNING_INFO_HIGH_QUALITY,
            bufferFormat: self.device.format,
            ..unsafe { std::mem::zeroed() }
        };
        call!(
            self.api,
            nvEncInitializeEncoder(self.handle, &mut initialize)
        )
    }

    pub(super) fn slot(&self, surface: &Surface, settings: &Settings) -> Result<Slot> {
        let mut register = sys::NV_ENC_REGISTER_RESOURCE {
            version: struct_version(5),
            resourceType: self.device.resource,
            width: settings.width,
            height: settings.height,
            pitch: surface.pitch,
            resourceToRegister: surface.pointer as *mut c_void,
            bufferFormat: self.device.format,
            bufferUsage: sys::NV_ENC_INPUT_IMAGE,
            ..unsafe { std::mem::zeroed() }
        };
        call!(self.api, nvEncRegisterResource(self.handle, &mut register))?;
        let mut bitstream = sys::NV_ENC_CREATE_BITSTREAM_BUFFER {
            version: struct_version(1),
            ..unsafe { std::mem::zeroed() }
        };
        call!(
            self.api,
            nvEncCreateBitstreamBuffer(self.handle, &mut bitstream)
        )?;
        Ok(Slot {
            registered: register.registeredResource,
            bitstream: bitstream.bitstreamBuffer,
            mapped: std::ptr::null_mut(),
        })
    }

    pub fn read(&self, bitstream: sys::NV_ENC_OUTPUT_PTR) -> Result<Packet> {
        let mut lock = sys::NV_ENC_LOCK_BITSTREAM {
            version: extended_struct_version(2),
            outputBitstream: bitstream,
            ..unsafe { std::mem::zeroed() }
        };
        call!(self.api, nvEncLockBitstream(self.handle, &mut lock))?;
        let data: Arc<[u8]> = unsafe {
            std::slice::from_raw_parts(
                lock.bitstreamBufferPtr as *const u8,
                lock.bitstreamSizeInBytes as usize,
            )
        }
        .into();
        call!(self.api, nvEncUnlockBitstream(self.handle, bitstream))?;
        Ok(Packet {
            pts: Duration::from_nanos(lock.outputTimeStamp),
            data,
            keyframe: matches!(
                lock.pictureType,
                sys::NV_ENC_PIC_TYPE_IDR | sys::NV_ENC_PIC_TYPE_I
            ),
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = call!(self.api, nvEncDestroyEncoder(self.handle));
    }
}

fn codec_guid(codec: Codec) -> sys::GUID {
    match codec {
        Codec::H264 => guid::CODEC_H264,
        Codec::Hevc => guid::CODEC_HEVC,
    }
}

fn configure(config: &mut sys::NV_ENC_CONFIG, settings: &Settings) {
    let keyframe_interval = settings.framerate;
    config.gopLength = keyframe_interval;
    config.frameIntervalP = 1;
    config.rcParams.rateControlMode = sys::NV_ENC_PARAMS_RC_VBR;
    config.rcParams.averageBitRate = settings.bitrate;
    config.rcParams.maxBitRate = settings.bitrate * 3 / 2;
    config.rcParams.vbvBufferSize = settings.bitrate;
    let vui = match settings.codec {
        Codec::H264 => {
            config.profileGUID = guid::H264_PROFILE_HIGH;
            let h264 = unsafe { &mut config.encodeCodecConfig.h264Config };
            h264.idrPeriod = keyframe_interval;
            h264.set_repeatSPSPPS(1);
            h264.chromaFormatIDC = 1;
            &mut h264.h264VUIParameters
        }
        Codec::Hevc => {
            config.profileGUID = guid::HEVC_PROFILE_MAIN;
            let hevc = unsafe { &mut config.encodeCodecConfig.hevcConfig };
            hevc.idrPeriod = keyframe_interval;
            hevc.set_repeatSPSPPS(1);
            hevc.set_chromaFormatIDC(1);
            &mut hevc.hevcVUIParameters
        }
    };
    vui.videoSignalTypePresentFlag = 1;
    vui.videoFormat = sys::NV_ENC_VUI_VIDEO_FORMAT_UNSPECIFIED;
    vui.videoFullRangeFlag = 0;
    vui.colourDescriptionPresentFlag = 1;
    vui.colourPrimaries = sys::NV_ENC_VUI_COLOR_PRIMARIES_BT709;
    vui.transferCharacteristics = sys::NV_ENC_VUI_TRANSFER_CHARACTERISTIC_BT709;
    vui.colourMatrix = sys::NV_ENC_VUI_MATRIX_COEFFS_BT709;
}
