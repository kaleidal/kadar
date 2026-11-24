use std::{ffi::c_void, sync::Arc, time::Duration};

use anyhow::Result;

use super::{
    Slot, Surface,
    api::{API_VERSION, Api, call, extended_struct_version, struct_version},
    guid, sys,
};
use crate::encode::{Packet, Settings};

pub const INPUT_FORMAT: sys::NV_ENC_BUFFER_FORMAT = sys::NV_ENC_BUFFER_FORMAT_ABGR;

pub struct Session {
    pub api: Api,
    pub handle: *mut c_void,
}

unsafe impl Send for Session {}
unsafe impl Sync for Session {}

impl Session {
    pub fn open(api: Api, context: *mut c_void, settings: &Settings) -> Result<Self> {
        let mut open = sys::NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS {
            version: struct_version(1),
            deviceType: sys::NV_ENC_DEVICE_TYPE_CUDA,
            device: context,
            apiVersion: API_VERSION,
            ..unsafe { std::mem::zeroed() }
        };
        let mut handle = std::ptr::null_mut();
        call!(api, nvEncOpenEncodeSessionEx(&mut open, &mut handle))?;
        let session = Self { api, handle };
        session.initialize(settings)?;
        Ok(session)
    }

    fn initialize(&self, settings: &Settings) -> Result<()> {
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
                guid::CODEC_HEVC,
                guid::PRESET_P5,
                sys::NV_ENC_TUNING_INFO_HIGH_QUALITY,
                &mut preset
            )
        )?;
        let mut config = preset.presetCfg;
        configure(&mut config, settings);
        let mut initialize = sys::NV_ENC_INITIALIZE_PARAMS {
            version: extended_struct_version(7),
            encodeGUID: guid::CODEC_HEVC,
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
            bufferFormat: INPUT_FORMAT,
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
            resourceType: sys::NV_ENC_INPUT_RESOURCE_TYPE_CUDADEVICEPTR,
            width: settings.width,
            height: settings.height,
            pitch: surface.pitch,
            resourceToRegister: surface.pointer as *mut c_void,
            bufferFormat: INPUT_FORMAT,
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

fn configure(config: &mut sys::NV_ENC_CONFIG, settings: &Settings) {
    let keyframe_interval = settings.framerate;
    config.profileGUID = guid::HEVC_PROFILE_MAIN;
    config.gopLength = keyframe_interval;
    config.frameIntervalP = 1;
    config.rcParams.rateControlMode = sys::NV_ENC_PARAMS_RC_VBR;
    config.rcParams.averageBitRate = settings.bitrate;
    config.rcParams.maxBitRate = settings.bitrate * 3 / 2;
    config.rcParams.vbvBufferSize = settings.bitrate;
    let hevc = unsafe { &mut config.encodeCodecConfig.hevcConfig };
    hevc.idrPeriod = keyframe_interval;
    hevc.set_repeatSPSPPS(1);
    hevc.set_chromaFormatIDC(1);
    let vui = &mut hevc.hevcVUIParameters;
    vui.videoSignalTypePresentFlag = 1;
    vui.videoFormat = sys::NV_ENC_VUI_VIDEO_FORMAT_UNSPECIFIED;
    vui.videoFullRangeFlag = 0;
    vui.colourDescriptionPresentFlag = 1;
    vui.colourPrimaries = sys::NV_ENC_VUI_COLOR_PRIMARIES_BT709;
    vui.transferCharacteristics = sys::NV_ENC_VUI_TRANSFER_CHARACTERISTIC_BT709;
    vui.colourMatrix = sys::NV_ENC_VUI_MATRIX_COEFFS_BT709;
}
