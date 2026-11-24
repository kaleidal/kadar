use super::atom::{Put, atom};
use crate::encode::{Audio, opus::SAMPLE_RATE};

pub fn sample_entry(audio: &Audio) -> Vec<u8> {
    atom(b"Opus", |bytes| {
        bytes.zeros(6);
        bytes.u16(1);
        bytes.zeros(8);
        bytes.u16(audio.channels);
        bytes.u16(16);
        bytes.zeros(4);
        bytes.u32(SAMPLE_RATE << 16);
        bytes.extend_from_slice(&atom(b"dOps", |config| {
            config.u8(0);
            config.u8(audio.channels as u8);
            config.u16(audio.pre_skip);
            config.u32(SAMPLE_RATE);
            config.u16(0);
            config.u8(0);
        }));
    })
}
