use std::{ops::Range, time::Duration};

use anyhow::{Result, ensure};
use jpeg_encoder::{ColorType, Encoder};

use super::Filmstrip;

const QUALITY: u8 = 80;
const BYTES_PER_PIXEL: usize = 4;

pub struct Sprite {
    pixels: Vec<u8>,
    frames: u32,
    frame_width: u32,
    frame_height: u32,
    color: ColorType,
}

impl Sprite {
    pub fn new(frames: u32, frame_width: u32, frame_height: u32, color: ColorType) -> Result<Self> {
        let width = u64::from(frames) * u64::from(frame_width);
        ensure!(
            width <= u64::from(u16::MAX) && frame_height <= u32::from(u16::MAX),
            "a {width}×{frame_height} filmstrip is too large for one image; take frames less often"
        );
        Ok(Self {
            pixels: vec![0; width as usize * frame_height as usize * BYTES_PER_PIXEL],
            frames,
            frame_width,
            frame_height,
            color,
        })
    }

    pub fn place(&mut self, index: u32, plane: &[u8], stride: usize) {
        let row = self.frame_width as usize * BYTES_PER_PIXEL;
        let sprite_row = row * self.frames as usize;
        let offset = index as usize * row;
        for (line, source) in plane
            .chunks(stride)
            .take(self.frame_height as usize)
            .enumerate()
        {
            let at = line * sprite_row + offset;
            self.pixels[at..at + row].copy_from_slice(&source[..row]);
        }
    }

    pub fn repeat(&mut self, index: u32, into: Range<u32>) {
        let row = self.frame_width as usize * BYTES_PER_PIXEL;
        let sprite_row = row * self.frames as usize;
        for line in self.pixels.chunks_exact_mut(sprite_row) {
            let from = index as usize * row;
            for target in into.clone() {
                line.copy_within(from..from + row, target as usize * row);
            }
        }
    }

    pub fn encode(self, every: Duration) -> Result<Filmstrip> {
        let mut jpeg = Vec::new();
        Encoder::new(&mut jpeg, QUALITY).encode(
            &self.pixels,
            (self.frames * self.frame_width) as u16,
            self.frame_height as u16,
            self.color,
        )?;
        Ok(Filmstrip {
            jpeg,
            frames: self.frames,
            frame_width: self.frame_width,
            frame_height: self.frame_height,
            every,
        })
    }
}
