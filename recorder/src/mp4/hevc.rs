use anyhow::{Context, Result, bail};

use super::atom::{Put, atom};

const VPS: u8 = 32;
const SPS: u8 = 33;
const PPS: u8 = 34;
const ACCESS_UNIT_DELIMITER: u8 = 35;

pub struct ParameterSets<'a> {
    vps: &'a [u8],
    sps: &'a [u8],
    pps: &'a [u8],
}

impl<'a> ParameterSets<'a> {
    pub fn from_keyframe(frame: &'a [u8]) -> Result<Self> {
        let find = |kind| {
            units(frame)
                .find(|unit| unit_type(unit) == kind)
                .context("the first keyframe has no HEVC parameter sets")
        };
        Ok(Self {
            vps: find(VPS)?,
            sps: find(SPS)?,
            pps: find(PPS)?,
        })
    }
}

pub fn sample_size(frame: &[u8]) -> u32 {
    samples(frame).map(|unit| 4 + unit.len() as u32).sum()
}

pub fn samples(frame: &[u8]) -> impl Iterator<Item = &[u8]> {
    units(frame).filter(|unit| !matches!(unit_type(unit), VPS | SPS | PPS | ACCESS_UNIT_DELIMITER))
}

pub fn sample_entry(width: u32, height: u32, sets: &ParameterSets) -> Result<Vec<u8>> {
    let configuration = configuration(sets)?;
    Ok(atom(b"hvc1", |bytes| {
        bytes.zeros(6);
        bytes.u16(1);
        bytes.zeros(16);
        bytes.u16(width as u16);
        bytes.u16(height as u16);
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

fn configuration(sets: &ParameterSets) -> Result<Vec<u8>> {
    let sps = Sps::parse(sets.sps)?;
    Ok(atom(b"hvcC", |bytes| {
        bytes.u8(1);
        bytes.extend_from_slice(&sps.profile_tier_level);
        bytes.u16(0xf000);
        bytes.u8(0xfc);
        bytes.u8(0xfc | sps.chroma_format);
        bytes.u8(0xf8 | sps.luma_depth_minus8);
        bytes.u8(0xf8 | sps.chroma_depth_minus8);
        bytes.u16(0);
        bytes.u8((sps.temporal_layers << 3) | (u8::from(sps.temporal_nesting) << 2) | 3);
        bytes.u8(3);
        for (kind, unit) in [(VPS, sets.vps), (SPS, sets.sps), (PPS, sets.pps)] {
            bytes.u8(0x80 | kind);
            bytes.u16(1);
            bytes.u16(unit.len() as u16);
            bytes.extend_from_slice(unit);
        }
    }))
}

fn units(stream: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut rest = stream;
    std::iter::from_fn(move || {
        let start = start_code(rest)?;
        rest = &rest[start..];
        let end = start_code(rest).map_or(rest.len(), |next| next - 3);
        let unit = &rest[..end];
        rest = &rest[end..];
        let trimmed = unit.len() - unit.iter().rev().take_while(|byte| **byte == 0).count();
        Some(&unit[..trimmed])
    })
    .filter(|unit| !unit.is_empty())
}

fn start_code(stream: &[u8]) -> Option<usize> {
    stream
        .windows(3)
        .position(|window| window == [0, 0, 1])
        .map(|index| index + 3)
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

fn unescape(escaped: &[u8]) -> Vec<u8> {
    let mut payload = Vec::with_capacity(escaped.len());
    let mut zeros = 0;
    for &byte in escaped {
        if zeros >= 2 && byte == 3 {
            zeros = 0;
            continue;
        }
        zeros = if byte == 0 { zeros + 1 } else { 0 };
        payload.push(byte);
    }
    payload
}

struct Bits<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Bits<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    fn skip(&mut self, count: usize) {
        self.position += count;
    }

    fn bits(&mut self, count: u32) -> Result<u32> {
        let mut value = 0;
        for _ in 0..count {
            let Some(byte) = self.bytes.get(self.position / 8) else {
                bail!("the HEVC sequence parameter set is truncated");
            };
            value = (value << 1) | u32::from((byte >> (7 - self.position % 8)) & 1);
            self.position += 1;
        }
        Ok(value)
    }

    fn golomb(&mut self) -> Result<u32> {
        let mut zeros = 0;
        while self.bits(1)? == 0 {
            zeros += 1;
        }
        Ok((1 << zeros) - 1 + self.bits(zeros)?)
    }
}
