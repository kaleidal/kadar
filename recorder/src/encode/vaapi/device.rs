use std::{
    fs::{File, OpenOptions},
    os::fd::AsRawFd,
    path::Path,
};

use anyhow::{Context, Result, bail};

use super::{
    hevc::Tools,
    sys::{self, Api, ConfigAttrib, call},
};
use crate::encode::Codec;

pub struct Display {
    pub api: Api,
    pub raw: sys::Display,
    _node: File,
}

unsafe impl Send for Display {}
unsafe impl Sync for Display {}

impl Display {
    fn open(node: &Path) -> Result<Self> {
        let api = Api::load().context("VA-API isn't available")?;
        let node = OpenOptions::new().read(true).write(true).open(node)?;
        let raw = unsafe { (api.get_display)(node.as_raw_fd()) };
        if raw.is_null() {
            bail!("couldn't open the GPU through VA-API");
        }
        unsafe { (api.functions.vaSetInfoCallback)(raw, None, std::ptr::null_mut()) };
        let display = Self {
            api,
            raw,
            _node: node,
        };
        let (mut major, mut minor) = (0, 0);
        call!(
            display.api,
            vaInitialize(display.raw, &mut major, &mut minor)
        )?;
        Ok(display)
    }

    fn entrypoints(&self, profile: i32) -> Vec<i32> {
        let capacity = unsafe { (self.api.functions.vaMaxNumEntrypoints)(self.raw) };
        let mut entrypoints = vec![0; capacity.max(0) as usize];
        let mut count = 0;
        match call!(
            self.api,
            vaQueryConfigEntrypoints(self.raw, profile, entrypoints.as_mut_ptr(), &mut count)
        ) {
            Ok(()) => {
                entrypoints.truncate(count as usize);
                entrypoints
            }
            Err(_) => Vec::new(),
        }
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        let _ = call!(self.api, vaTerminate(self.raw));
    }
}

/// What the chosen encoder supports, queried once per GPU.
#[derive(Clone, Copy)]
pub struct Capabilities {
    pub codec: Codec,
    pub rate_control: u32,
    pub packed: u32,
    pub gpb: bool,
    pub tools: Tools,
    pub alignment: (u32, u32),
    pub minimum: (u32, u32),
}

/// A VA-API encoder configuration on a DRM render node.
pub struct Device {
    pub display: Display,
    pub config: sys::Id,
    pub capabilities: Capabilities,
}

impl Device {
    pub fn open(node: &Path) -> Result<Self> {
        let display = Display::open(node)?;
        let mut failures = Vec::new();
        for &codec in Codec::PREFERRED {
            let profile = profile(codec);
            let entrypoints = display.entrypoints(profile);
            for entrypoint in [sys::ENTRYPOINT_ENCODE, sys::ENTRYPOINT_ENCODE_LOW_POWER] {
                if !entrypoints.contains(&entrypoint) {
                    continue;
                }
                match configure(&display, codec, profile, entrypoint) {
                    Ok((config, capabilities)) => {
                        return Ok(Self {
                            display,
                            config,
                            capabilities,
                        });
                    }
                    Err(error) => failures.push(format!("{error:#}")),
                }
            }
        }
        if failures.is_empty() {
            bail!("the GPU can't encode any video format Kadar records");
        }
        bail!(
            "the GPU can't encode any video format Kadar records ({})",
            failures.join("; ")
        )
    }

    pub fn minimum_size(&self) -> (u32, u32) {
        self.capabilities.minimum
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        let _ = call!(
            self.display.api,
            vaDestroyConfig(self.display.raw, self.config)
        );
    }
}

fn profile(codec: Codec) -> i32 {
    match codec {
        Codec::H264 => sys::PROFILE_H264_HIGH,
        Codec::Hevc => sys::PROFILE_HEVC_MAIN,
    }
}

fn configure(
    display: &Display,
    codec: Codec,
    profile: i32,
    entrypoint: i32,
) -> Result<(sys::Id, Capabilities)> {
    let mut attributes = [
        sys::ATTRIB_RT_FORMAT,
        sys::ATTRIB_RATE_CONTROL,
        sys::ATTRIB_PACKED_HEADERS,
        sys::ATTRIB_MAX_REFERENCES,
        sys::ATTRIB_PREDICTION_DIRECTION,
        sys::ATTRIB_HEVC_FEATURES,
        sys::ATTRIB_HEVC_BLOCK_SIZES,
    ]
    .map(|kind| ConfigAttrib { kind, value: 0 });
    let queried = match codec {
        Codec::H264 => 5,
        Codec::Hevc => attributes.len(),
    };
    call!(
        display.api,
        vaGetConfigAttributes(
            display.raw,
            profile,
            entrypoint,
            attributes.as_mut_ptr(),
            queried as i32
        )
    )?;
    let [
        format,
        rate,
        packed,
        references,
        prediction,
        features,
        blocks,
    ] = attributes.map(|attribute| attribute.value);
    let supports = |value: u32, flag: u32| value != sys::ATTRIB_NOT_SUPPORTED && value & flag != 0;
    if !supports(format, sys::RT_FORMAT_YUV420) {
        bail!("the encoder can't take 8-bit 4:2:0 frames");
    }
    let rate_control = [sys::RC_VBR, sys::RC_CBR]
        .into_iter()
        .find(|mode| supports(rate, *mode))
        .context("the encoder has no bitrate control")?;
    if !supports(references, 0xffff) {
        bail!("the encoder can't reference earlier frames");
    }
    let gpb = codec == Codec::Hevc
        && supports(prediction, sys::PREDICTION_BI_NOT_EMPTY)
        && references >> 16 & 0xffff > 0;
    let packed = match packed {
        sys::ATTRIB_NOT_SUPPORTED => 0,
        packed => packed & (sys::PACKED_SEQUENCE | sys::PACKED_SLICE),
    };
    let tools = match codec {
        Codec::H264 => Tools::new(sys::ATTRIB_NOT_SUPPORTED, sys::ATTRIB_NOT_SUPPORTED),
        Codec::Hevc => Tools::new(features, blocks),
    };
    let mut requested = vec![
        ConfigAttrib {
            kind: sys::ATTRIB_RT_FORMAT,
            value: sys::RT_FORMAT_YUV420,
        },
        ConfigAttrib {
            kind: sys::ATTRIB_RATE_CONTROL,
            value: rate_control,
        },
    ];
    if packed != 0 {
        requested.push(ConfigAttrib {
            kind: sys::ATTRIB_PACKED_HEADERS,
            value: packed,
        });
    }
    let mut config = sys::INVALID_ID;
    call!(
        display.api,
        vaCreateConfig(
            display.raw,
            profile,
            entrypoint,
            requested.as_mut_ptr(),
            requested.len() as i32,
            &mut config
        )
    )?;
    let (minimum, alignment) = match surface_limits(display, config) {
        Ok(limits) => limits,
        Err(error) => {
            let _ = call!(display.api, vaDestroyConfig(display.raw, config));
            return Err(error);
        }
    };
    let block = match codec {
        Codec::H264 => 16,
        Codec::Hevc => tools.alignment,
    };
    Ok((
        config,
        Capabilities {
            codec,
            rate_control,
            packed,
            gpb,
            tools,
            alignment: (alignment.0.max(block), alignment.1.max(block)),
            minimum,
        },
    ))
}

fn surface_limits(display: &Display, config: sys::Id) -> Result<((u32, u32), (u32, u32))> {
    let mut count = 0;
    call!(
        display.api,
        vaQuerySurfaceAttributes(display.raw, config, std::ptr::null_mut(), &mut count)
    )?;
    let mut attributes = vec![
        sys::SurfaceAttrib {
            kind: 0,
            flags: 0,
            value: sys::GenericValue {
                kind: 0,
                value: sys::GenericUnion { integer: 0 },
            },
        };
        count as usize
    ];
    call!(
        display.api,
        vaQuerySurfaceAttributes(display.raw, config, attributes.as_mut_ptr(), &mut count)
    )?;
    let (mut minimum, mut alignment) = ((1, 1), (1, 1));
    for attribute in &attributes[..count as usize] {
        let value = unsafe { attribute.value.value.integer } as u32;
        match attribute.kind {
            sys::SURFACE_MIN_WIDTH => minimum.0 = value,
            sys::SURFACE_MIN_HEIGHT => minimum.1 = value,
            sys::SURFACE_ALIGNMENT => alignment = (1 << (value & 0xf), 1 << ((value >> 4) & 0xf)),
            _ => {}
        }
    }
    Ok((minimum, alignment))
}
