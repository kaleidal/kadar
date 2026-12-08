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
const MARK_LENGTH: f32 = 0.25;
const NOTES: [(f32, f32); 2] = [(0.0, 1046.5), (0.075, 1568.0)];
const MARK: [(f32, f32); 1] = [(0.0, 1568.0)];

pub fn saved() {
    sound(chime(&NOTES, LENGTH, true));
}

pub fn marked() {
    sound(chime(&MARK, MARK_LENGTH, false));
}

fn sound(samples: Vec<f32>) {
    std::thread::Builder::new()
        .name("kadar-cue".into())
        .spawn(move || {
            if let Err(error) = play(&samples, SAMPLE_RATE) {
                eprintln!("Couldn't play the clip sound: {error:#}");
            }
        })
        .expect("the cue thread starts");
}

fn chime(notes: &[(f32, f32)], length: f32, thumped: bool) -> Vec<f32> {
    let rate = SAMPLE_RATE as f32;
    (0..(length * rate) as usize)
        .map(|index| {
            let time = index as f32 / rate;
            let tones: f32 = notes
                .iter()
                .map(|&(start, frequency)| note(time - start, frequency))
                .sum();
            let body = if thumped { thump(time) } else { 0.0 };
            (tones + body).tanh() * 0.5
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
