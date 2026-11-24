use anyhow::{Context, Result};

use super::{
    atom::{Put, atom},
    nal::{Bits, unescape, units},
};

const VPS: u8 = 32;
const SPS: u8 = 33;
const PPS: u8 = 34;
const ACCESS_UNIT_DELIMITER: u8 = 35;

pub fn is_sample(unit: &[u8]) -> bool {
    !matches!(unit_type(unit), VPS | SPS | PPS | ACCESS_UNIT_DELIMITER)
}

pub fn configuration(keyframe: &[u8]) -> Result<Vec<u8>> {
    let find = |kind| {
        units(keyframe)
            .find(|unit| unit_type(unit) == kind)
            .context("the first keyframe has no HEVC parameter sets")
    };
    let (vps, sps, pps) = (find(VPS)?, find(SPS)?, find(PPS)?);
    let parsed = Sps::parse(sps)?;
    Ok(atom(b"hvcC", |bytes| {
        bytes.u8(1);
        bytes.extend_from_slice(&parsed.profile_tier_level);
        bytes.u16(0xf000);
        bytes.u8(0xfc);
        bytes.u8(0xfc | parsed.chroma_format);
        bytes.u8(0xf8 | parsed.luma_depth_minus8);
        bytes.u8(0xf8 | parsed.chroma_depth_minus8);
        bytes.u16(0);
        bytes.u8((parsed.temporal_layers << 3) | (u8::from(parsed.temporal_nesting) << 2) | 3);
        bytes.u8(3);
        for (kind, unit) in [(VPS, vps), (SPS, sps), (PPS, pps)] {
            bytes.u8(0x80 | kind);
            bytes.u16(1);
            bytes.u16(unit.len() as u16);
            bytes.extend_from_slice(unit);
        }
    }))
}

fn unit_type(unit: &[u8]) -> u8 {
    (unit[0] >> 1) & 0x3f
}

struct Sps {
    profile_tier_level: [u8; 12],
    temporal_layers: u8,
    temporal_nesting: bool,
    chroma_format: u8,
    luma_depth_minus8: u8,
    chroma_depth_minus8: u8,
}

impl Sps {
    fn parse(unit: &[u8]) -> Result<Self> {
        let payload = unescape(&unit[2..]);
        let mut reader = Bits::new(&payload);
        reader.skip(4);
        let sub_layers = reader.bits(3)? as usize;
        let temporal_nesting = reader.bits(1)? == 1;
        let mut profile_tier_level = [0; 12];
        for byte in &mut profile_tier_level {
            *byte = reader.bits(8)? as u8;
        }
        let mut present = Vec::with_capacity(sub_layers);
        for _ in 0..sub_layers {
            present.push((reader.bits(1)? == 1, reader.bits(1)? == 1));
        }
        if sub_layers > 0 {
            reader.skip(2 * (8 - sub_layers));
        }
        for (profile, level) in present {
            reader.skip(if profile { 88 } else { 0 } + if level { 8 } else { 0 });
        }
        reader.golomb()?;
        let chroma_format = reader.golomb()? as u8;
        if chroma_format == 3 {
            reader.skip(1);
        }
        reader.golomb()?;
        reader.golomb()?;
        if reader.bits(1)? == 1 {
            for _ in 0..4 {
                reader.golomb()?;
            }
        }
        Ok(Self {
            profile_tier_level,
            temporal_layers: sub_layers as u8 + 1,
            temporal_nesting,
            chroma_format,
            luma_depth_minus8: reader.golomb()? as u8,
            chroma_depth_minus8: reader.golomb()? as u8,
        })
    }
}
