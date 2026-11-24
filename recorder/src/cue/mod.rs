#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux::play;
#[cfg(target_os = "windows")]
use windows::play;

use std::f32::consts::TAU;

const SAMPLE_RATE: u32 = 48_000;
const LENGTH: f32 = 0.42;
const NOTES: [(f32, f32); 2] = [(0.0, 1046.5), (0.075, 1568.0)];

pub fn saved() {
    std::thread::Builder::new()
        .name("kadar-cue".into())
        .spawn(|| {
            if let Err(error) = play(&chime(), SAMPLE_RATE) {
                eprintln!("Couldn't play the clip sound: {error:#}");
            }
        })
        .expect("the cue thread starts");
}

fn chime() -> Vec<f32> {
    let rate = SAMPLE_RATE as f32;
    (0..(LENGTH * rate) as usize)
        .map(|index| {
            let time = index as f32 / rate;
            let notes: f32 = NOTES
                .iter()
                .map(|&(start, frequency)| note(time - start, frequency))
                .sum();
            (notes + thump(time)).tanh() * 0.5
        })
        .collect()
}

fn note(time: f32, frequency: f32) -> f32 {
    if time < 0.0 {
        return 0.0;
    }
    let envelope = (time / 0.004).min(1.0) * (-time / 0.09).exp();
    let tone = (TAU * frequency * time).sin()
        + 0.35 * (TAU * 2.0 * frequency * time).sin()
        + 0.12 * (TAU * 3.0 * frequency * time).sin();
    0.42 * envelope * tone
}

fn thump(time: f32) -> f32 {
    let frequency = 120.0 + 100.0 * (-time / 0.02).exp();
    0.5 * (-time / 0.028).exp() * (TAU * frequency * time).sin()
}
