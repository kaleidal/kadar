use anyhow::{Context, Result};

use super::{
    atom::{Put, atom},
    nal::{Bits, unescape, units},
};

const SPS: u8 = 7;
const PPS: u8 = 8;
const ACCESS_UNIT_DELIMITER: u8 = 9;
const HIGH_PROFILES: [u8; 9] = [100, 110, 122, 244, 44, 83, 86, 118, 128];

pub fn is_sample(unit: &[u8]) -> bool {
    !matches!(unit_type(unit), SPS | PPS | ACCESS_UNIT_DELIMITER)
}

pub fn configuration(keyframe: &[u8]) -> Result<Vec<u8>> {
    let find = |kind| {
        units(keyframe)
            .find(|unit| unit_type(unit) == kind)
            .context("the first keyframe has no H.264 parameter sets")
    };
    let (sps, pps) = (find(SPS)?, find(PPS)?);
    let profile = sps[1];
    let chroma = HIGH_PROFILES
        .contains(&profile)
        .then(|| Chroma::parse(sps))
        .transpose()?;
    Ok(atom(b"avcC", |bytes| {
        bytes.u8(1);
        bytes.extend_from_slice(&sps[1..4]);
        bytes.u8(0xff);
        bytes.u8(0xe1);
        bytes.u16(sps.len() as u16);
        bytes.extend_from_slice(sps);
        bytes.u8(1);
        bytes.u16(pps.len() as u16);
        bytes.extend_from_slice(pps);
        if let Some(chroma) = chroma {
            bytes.u8(0xfc | chroma.format);
            bytes.u8(0xf8 | chroma.luma_depth_minus8);
            bytes.u8(0xf8 | chroma.chroma_depth_minus8);
            bytes.u8(0);
        }
    }))
}

fn unit_type(unit: &[u8]) -> u8 {
    unit[0] & 0x1f
}

struct Chroma {
    format: u8,
    luma_depth_minus8: u8,
    chroma_depth_minus8: u8,
}

impl Chroma {
    fn parse(sps: &[u8]) -> Result<Self> {
        let payload = unescape(&sps[4..]);
        let mut reader = Bits::new(&payload);
        reader.golomb()?;
        let format = reader.golomb()? as u8;
        if format == 3 {
            reader.skip(1);
        }
        Ok(Self {
            format,
            luma_depth_minus8: reader.golomb()? as u8,
            chroma_depth_minus8: reader.golomb()? as u8,
        })
    }
}
