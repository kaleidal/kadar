use std::time::Duration;

use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

const TICKS_PER_SECOND: i128 = 10_000_000;

#[derive(Clone, Copy)]
pub struct Clock {
    epoch: i64,
}

impl Clock {
    pub fn start() -> Self {
        Self { epoch: now() }
    }

    pub fn since(self, ticks: i64) -> Duration {
        Duration::from_nanos((ticks - self.epoch).max(0) as u64 * 100)
    }

    pub fn elapsed(self) -> Duration {
        self.since(now())
    }
}

fn now() -> i64 {
    let (mut counter, mut frequency) = (0, 0);
    unsafe {
        let _ = QueryPerformanceCounter(&mut counter);
        let _ = QueryPerformanceFrequency(&mut frequency);
    }
    (i128::from(counter) * TICKS_PER_SECOND / i128::from(frequency)) as i64
}
