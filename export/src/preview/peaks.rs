use std::time::Duration;

const FLOOR_DECIBELS: f32 = 60.0;

pub trait Sample: Copy {
    fn level(self) -> f32;
}

impl Sample for i16 {
    fn level(self) -> f32 {
        f32::from(self.unsigned_abs()) / f32::from(i16::MAX)
    }
}

impl Sample for f32 {
    fn level(self) -> f32 {
        self.abs()
    }
}

pub struct Peaks {
    per_second: u32,
    levels: Vec<f32>,
}

impl Peaks {
    pub fn new(per_second: u32) -> Self {
        Self {
            per_second,
            levels: Vec::new(),
        }
    }

    pub fn add<S: Sample>(&mut self, at: Duration, rate: u32, channels: usize, samples: &[S]) {
        let first = (at.as_nanos() * u128::from(rate) / 1_000_000_000) as u64;
        let frames = (samples.len() / channels) as u64;
        let rate = u64::from(rate);
        let per_second = u64::from(self.per_second);
        let mut frame = 0;
        while frame < frames {
            let bucket = (first + frame) * per_second / rate;
            let end = ((bucket + 1) * rate)
                .div_ceil(per_second)
                .min(first + frames)
                - first;
            let peak = samples[frame as usize * channels..end as usize * channels]
                .iter()
                .fold(0.0_f32, |peak, sample| peak.max(sample.level()));
            let bucket = bucket as usize;
            if self.levels.len() <= bucket {
                self.levels.resize(bucket + 1, 0.0);
            }
            self.levels[bucket] = self.levels[bucket].max(peak);
            frame = end;
        }
    }

    pub fn finish(&mut self, duration: Duration) -> Vec<u8> {
        let length = (duration.as_secs_f64() * f64::from(self.per_second)).ceil() as usize;
        self.levels.resize(length, 0.0);
        self.levels.drain(..).map(perceived).collect()
    }
}

fn perceived(peak: f32) -> u8 {
    let decibels = 20.0 * peak.max(f32::MIN_POSITIVE).log10();
    ((1.0 + decibels / FLOOR_DECIBELS).clamp(0.0, 1.0) * 255.0).round() as u8
}
