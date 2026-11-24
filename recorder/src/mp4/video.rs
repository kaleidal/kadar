use anyhow::Result;

use super::{
    atom::{Put, atom},
    h264, hevc, nal,
};
use crate::encode::{Codec, Settings};

pub fn sample_entry(settings: &Settings, keyframe: &[u8]) -> Result<Vec<u8>> {
    let (kind, configuration) = match settings.codec {
        Codec::H264 => (b"avc1", h264::configuration(keyframe)?),
        Codec::Hevc => (b"hvc1", hevc::configuration(keyframe)?),
    };
    Ok(atom(kind, |bytes| {
        bytes.zeros(6);
        bytes.u16(1);
        bytes.zeros(16);
        bytes.u16(settings.width as u16);
        bytes.u16(settings.height as u16);
        bytes.u32(0x0048_0000);
        bytes.u32(0x0048_0000);
        bytes.u32(0);
        bytes.u16(1);
        bytes.zeros(32);
        bytes.u16(0x0018);
        bytes.u16(0xffff);
        bytes.extend_from_slice(&configuration);
        bytes.extend_from_slice(&atom(b"colr", |colour| {
            colour.extend_from_slice(b"nclx");
            colour.u16(1);
            colour.u16(1);
            colour.u16(1);
            colour.u8(0);
        }));
    }))
}

pub fn samples(codec: Codec, frame: &[u8]) -> impl Iterator<Item = &[u8]> {
    let keep = match codec {
        Codec::H264 => h264::is_sample,
        Codec::Hevc => hevc::is_sample,
    };
    nal::units(frame).filter(move |unit| keep(unit))
}

pub fn sample_size(codec: Codec, frame: &[u8]) -> u32 {
    samples(codec, frame)
        .map(|unit| 4 + unit.len() as u32)
        .sum()
}
