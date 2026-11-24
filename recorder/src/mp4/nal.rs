use anyhow::{Result, bail};

pub fn units(stream: &[u8]) -> impl Iterator<Item = &[u8]> {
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

pub fn unescape(escaped: &[u8]) -> Vec<u8> {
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

pub struct Bits<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Bits<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    pub fn skip(&mut self, count: usize) {
        self.position += count;
    }

    pub fn bits(&mut self, count: u32) -> Result<u32> {
        let mut value = 0;
        for _ in 0..count {
            let Some(byte) = self.bytes.get(self.position / 8) else {
                bail!("the video's sequence parameter set is truncated");
            };
            value = (value << 1) | u32::from((byte >> (7 - self.position % 8)) & 1);
            self.position += 1;
        }
        Ok(value)
    }

    pub fn golomb(&mut self) -> Result<u32> {
        let mut zeros = 0;
        while self.bits(1)? == 0 {
            zeros += 1;
        }
        Ok((1 << zeros) - 1 + self.bits(zeros)?)
    }
}
