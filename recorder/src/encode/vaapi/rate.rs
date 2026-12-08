use anyhow::Result;

use super::{picture::Batch, sys};

const MACROBLOCK_RATE_CONTROL_OFF: u32 = 2 << 3;

/// Bitrate control matching NVENC's: VBR peaking at 1.5x the average with a one second buffer, or CBR where VBR is missing.
#[derive(Clone, Copy)]
pub struct Rate {
    pub mode: u32,
    bitrate: u32,
    framerate: u32,
}

impl Rate {
    pub fn new(mode: u32, bitrate: u32, framerate: u32) -> Self {
        Self {
            mode,
            bitrate,
            framerate,
        }
    }

    pub fn peak(&self) -> u32 {
        if self.mode == sys::RC_VBR {
            self.bitrate * 3 / 2
        } else {
            self.bitrate
        }
    }

    pub fn submit(&self, batch: &mut Batch) -> Result<()> {
        let peak = self.peak();
        batch.misc(
            sys::MISC_RATE_CONTROL,
            sys::RateControl {
                bits_per_second: peak,
                target_percentage: (u64::from(self.bitrate) * 100 / u64::from(peak)) as u32,
                window_size: (u64::from(self.bitrate) * 1000 / u64::from(peak)) as u32,
                flags: MACROBLOCK_RATE_CONTROL_OFF,
                ..Default::default()
            },
        )?;
        batch.misc(
            sys::MISC_HRD,
            sys::Hrd {
                initial_buffer_fullness: self.bitrate / 4 * 3,
                buffer_size: self.bitrate,
                ..Default::default()
            },
        )?;
        batch.misc(
            sys::MISC_FRAMERATE,
            sys::FrameRate {
                framerate: (1 << 16) | self.framerate,
                ..Default::default()
            },
        )
    }
}
