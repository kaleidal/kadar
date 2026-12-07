mod activate;
mod others;
mod processes;

use std::{
    sync::{Arc, Mutex, mpsc},
    thread::JoinHandle,
};

use anyhow::{Context, Result};
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0},
    Media::{Audio::*, Multimedia::WAVE_FORMAT_IEEE_FLOAT},
    System::{
        Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
        Threading::{CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects},
    },
};

use super::{Agile, Report, clock::Clock};
use crate::{
    encode::opus::{Encoder, SAMPLE_RATE, samples_duration},
    output::Output,
};
use others::Others;

const BUFFER: i64 = 2_000_000;
const BYTES_PER_SAMPLE: u16 = 4;
const CHANNELS_STEREO: u16 = 2;

/// A sound source Kadar records to its own track, so the editor can set each
/// one's level. When the game and Discord have tracks, Desktop leaves them
/// out, so playing every track at once hears each sound once.
#[derive(Clone, Copy)]
pub enum Input {
    Desktop {
        game: Option<u32>,
        discord: Option<u32>,
    },
    Game(u32),
    Discord(u32),
    Microphone,
}

impl Input {
    /// The game's own sound and Discord's, beside the rest of the desktop and
    /// the microphone.
    pub fn everything(window: Option<isize>, microphone: bool) -> Vec<Self> {
        let game = window.and_then(processes::owner);
        let discord = processes::discord().filter(|discord| Some(*discord) != game);
        let mut inputs = vec![Self::Desktop { game, discord }];
        inputs.extend(game.map(Self::Game));
        inputs.extend(discord.map(Self::Discord));
        if microphone {
            inputs.push(Self::Microphone);
        }
        inputs
    }

    fn name(self) -> &'static str {
        match self {
            Self::Desktop { .. } => "Desktop",
            Self::Game(_) => "Game",
            Self::Discord(_) => "Discord",
            Self::Microphone => "Microphone",
        }
    }

    fn channels(self) -> u16 {
        match self {
            Self::Microphone => 1,
            _ => CHANNELS_STEREO,
        }
    }

    fn bitrate(self) -> i32 {
        match self {
            Self::Desktop { .. } | Self::Game(_) => 160_000,
            Self::Discord(_) | Self::Microphone => 96_000,
        }
    }

    /// Whether losing this source should leave the rest recording. The game
    /// or Discord may simply have quit.
    fn optional(self) -> bool {
        matches!(self, Self::Game(_) | Self::Discord(_))
    }
}

pub struct Audio {
    quit: HANDLE,
    threads: Vec<JoinHandle<()>>,
}

impl Audio {
    pub fn start(
        inputs: &[Input],
        output: &Arc<Mutex<Output>>,
        clock: Clock,
        report: &Report,
    ) -> Result<Self> {
        let quit = unsafe { CreateEventW(None, true, false, None) }?;
        let mut audio = Self {
            quit,
            threads: Vec::new(),
        };
        for &input in inputs {
            let (ready, started) = mpsc::channel();
            let (output, report, quit) = (output.clone(), report.clone(), Agile(quit));
            audio.threads.push(
                std::thread::Builder::new()
                    .name(format!("kadar-{}", input.name().to_lowercase()))
                    .spawn(move || {
                        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                        match Source::open(input, &output, clock) {
                            Ok(mut source) => {
                                let _ = ready.send(Ok(()));
                                let result = source.run(*quit.get());
                                if let Err(error) = result {
                                    if input.optional() {
                                        eprintln!("{} audio stopped: {error:#}", input.name());
                                    } else {
                                        report.fail(
                                            error
                                                .context(format!("{} audio stopped", input.name())),
                                        );
                                    }
                                }
                            }
                            Err(error) => {
                                let _ = ready.send(Err(error));
                            }
                        }
                        unsafe { CoUninitialize() };
                    })?,
            );
            if let Err(error) = started.recv().context("audio capture didn't start")? {
                eprintln!("Not recording {} audio: {error:#}", input.name());
            }
        }
        Ok(audio)
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(self.quit);
        }
        for thread in self.threads.drain(..) {
            thread.join().expect("audio thread panicked");
        }
        unsafe {
            let _ = CloseHandle(self.quit);
        }
    }
}

enum Source {
    Stream(Stream),
    Others(Others),
}

impl Source {
    fn open(input: Input, output: &Arc<Mutex<Output>>, clock: Clock) -> Result<Self> {
        let (encoder, format) =
            Encoder::new(input.name(), true, input.channels(), input.bitrate())?;
        let client = match input {
            Input::Desktop {
                game: None,
                discord: None,
            } => activate::everything_but_this_app()?,
            Input::Desktop { game, discord } => {
                let excluded = [Some(std::process::id()), game, discord]
                    .into_iter()
                    .flatten()
                    .collect();
                let track = add_track(output, format);
                return Ok(Self::Others(Others::open(
                    excluded, encoder, track, output, clock,
                )));
            }
            Input::Game(process) | Input::Discord(process) => activate::only(process)?,
            Input::Microphone => activate::default_microphone()?,
        };
        let channels = input.channels();
        let loopback = !matches!(input, Input::Microphone);
        let (capture, ready) = open(&client, channels, loopback)?;
        Ok(Self::Stream(Stream {
            client,
            capture,
            ready,
            encoder,
            channels: usize::from(channels),
            track: add_track(output, format),
            output: output.clone(),
            clock,
            silence: Vec::new(),
        }))
    }

    fn run(&mut self, quit: HANDLE) -> Result<()> {
        match self {
            Self::Stream(stream) => stream.run(quit),
            Self::Others(others) => others.run(quit),
        }
    }
}

fn add_track(output: &Arc<Mutex<Output>>, format: crate::encode::Audio) -> usize {
    output
        .lock()
        .expect("the output is poisoned")
        .add_audio(format)
}

/// Starts a client delivering float samples at Kadar's rate, waking an event
/// each time a packet is ready.
fn open(
    client: &IAudioClient,
    channels: u16,
    loopback: bool,
) -> Result<(IAudioCaptureClient, HANDLE)> {
    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
        nChannels: channels,
        nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: SAMPLE_RATE * u32::from(channels * BYTES_PER_SAMPLE),
        nBlockAlign: channels * BYTES_PER_SAMPLE,
        wBitsPerSample: BYTES_PER_SAMPLE * 8,
        cbSize: 0,
    };
    let mut flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK
        | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
        | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
    if loopback {
        flags |= AUDCLNT_STREAMFLAGS_LOOPBACK;
    }
    unsafe { client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, BUFFER, 0, &format, None) }?;
    let ready = unsafe { CreateEventW(None, false, false, None) }?;
    let started = (|| -> Result<IAudioCaptureClient> {
        unsafe { client.SetEventHandle(ready) }?;
        let capture = unsafe { client.GetService::<IAudioCaptureClient>() }?;
        unsafe { client.Start() }?;
        Ok(capture)
    })();
    match started {
        Ok(capture) => Ok((capture, ready)),
        Err(error) => {
            unsafe {
                let _ = CloseHandle(ready);
            }
            Err(error)
        }
    }
}

struct Stream {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    ready: HANDLE,
    encoder: Encoder,
    channels: usize,
    track: usize,
    output: Arc<Mutex<Output>>,
    clock: Clock,
    silence: Vec<f32>,
}

impl Stream {
    fn run(&mut self, quit: HANDLE) -> Result<()> {
        loop {
            let woken = unsafe { WaitForMultipleObjects(&[self.ready, quit], false, INFINITE) };
            if woken != WAIT_OBJECT_0 {
                return Ok(());
            }
            while unsafe { self.capture.GetNextPacketSize() }? > 0 {
                if !self.read()? {
                    break;
                }
            }
        }
    }

    /// Reads one packet, and says whether it held anything.
    fn read(&mut self) -> Result<bool> {
        let (mut data, mut frames, mut flags, mut position) = (std::ptr::null_mut(), 0, 0, 0);
        unsafe {
            self.capture.GetBuffer(
                &mut data,
                &mut frames,
                &mut flags,
                None,
                Some(&mut position),
            )
        }?;
        if frames == 0 {
            unsafe { self.capture.ReleaseBuffer(0) }?;
            return Ok(false);
        }
        let count = frames as usize * self.channels;
        let samples: &[f32] = if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
            self.silence.resize(count, 0.0);
            &self.silence
        } else {
            unsafe { samples(data, count) }
        };
        let captured = if position == 0 {
            self.clock
                .elapsed()
                .saturating_sub(samples_duration(frames as usize))
        } else {
            self.clock.since(position as i64)
        };
        let (output, track) = (&self.output, self.track);
        let encoded = self.encoder.push(samples, captured, |packet| {
            output
                .lock()
                .expect("the output is poisoned")
                .push_audio(track, packet);
        });
        unsafe { self.capture.ReleaseBuffer(frames) }?;
        encoded.map(|()| true)
    }
}

/// The samples in a buffer WASAPI handed over. When the process being
/// recorded quits, it can hand over an empty packet with no buffer at all.
///
/// # Safety
///
/// `data` must be null or point at `count` samples that stay valid until the
/// buffer is released.
unsafe fn samples<'a>(data: *const u8, count: usize) -> &'a [f32] {
    if data.is_null() || count == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data.cast(), count) }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.ready);
        }
    }
}
