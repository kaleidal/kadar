mod activate;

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
    replay::Replay,
};

const BUFFER: i64 = 2_000_000;
const BYTES_PER_SAMPLE: u16 = 4;

#[derive(Clone, Copy)]
pub enum Input {
    Desktop,
    Microphone,
}

impl Input {
    fn name(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Microphone => "Microphone",
        }
    }

    fn channels(self) -> u16 {
        match self {
            Self::Desktop => 2,
            Self::Microphone => 1,
        }
    }

    fn bitrate(self) -> i32 {
        match self {
            Self::Desktop => 160_000,
            Self::Microphone => 96_000,
        }
    }

    fn client(self) -> Result<IAudioClient> {
        match self {
            Self::Desktop => activate::everything_but_this_app(),
            Self::Microphone => activate::default_microphone(),
        }
    }

    fn flags(self) -> u32 {
        let flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK
            | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
            | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        match self {
            Self::Desktop => flags | AUDCLNT_STREAMFLAGS_LOOPBACK,
            Self::Microphone => flags,
        }
    }
}

pub struct Audio {
    quit: HANDLE,
    threads: Vec<JoinHandle<()>>,
}

impl Audio {
    pub fn start(
        inputs: &[Input],
        replay: &Arc<Mutex<Replay>>,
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
            let (replay, report, quit) = (replay.clone(), report.clone(), Agile(quit));
            audio.threads.push(
                std::thread::Builder::new()
                    .name(format!("kadar-{}", input.name().to_lowercase()))
                    .spawn(move || {
                        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                        match Stream::open(input, &replay, clock) {
                            Ok(mut stream) => {
                                let _ = ready.send(Ok(()));
                                if let Err(error) = stream.run(*quit.get()) {
                                    report.fail(
                                        error.context(format!("{} audio stopped", input.name())),
                                    );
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

struct Stream {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    ready: HANDLE,
    encoder: Encoder,
    channels: usize,
    track: usize,
    replay: Arc<Mutex<Replay>>,
    clock: Clock,
    silence: Vec<f32>,
}

impl Stream {
    fn open(input: Input, replay: &Arc<Mutex<Replay>>, clock: Clock) -> Result<Self> {
        let channels = input.channels();
        let client = input.client()?;
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
            nChannels: channels,
            nSamplesPerSec: SAMPLE_RATE,
            nAvgBytesPerSec: SAMPLE_RATE * u32::from(channels * BYTES_PER_SAMPLE),
            nBlockAlign: channels * BYTES_PER_SAMPLE,
            wBitsPerSample: BYTES_PER_SAMPLE * 8,
            cbSize: 0,
        };
        unsafe {
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                input.flags(),
                BUFFER,
                0,
                &format,
                None,
            )
        }?;
        let ready = unsafe { CreateEventW(None, false, false, None) }?;
        unsafe { client.SetEventHandle(ready) }?;
        let capture = unsafe { client.GetService::<IAudioCaptureClient>() }?;
        let (encoder, format) = Encoder::new(input.name(), channels, input.bitrate())?;
        let track = replay
            .lock()
            .expect("replay buffer is poisoned")
            .add_audio(format);
        unsafe { client.Start() }?;
        Ok(Self {
            client,
            capture,
            ready,
            encoder,
            channels: usize::from(channels),
            track,
            replay: replay.clone(),
            clock,
            silence: Vec::new(),
        })
    }

    fn run(&mut self, quit: HANDLE) -> Result<()> {
        loop {
            let woken = unsafe { WaitForMultipleObjects(&[self.ready, quit], false, INFINITE) };
            if woken != WAIT_OBJECT_0 {
                return Ok(());
            }
            while unsafe { self.capture.GetNextPacketSize() }? > 0 {
                self.read()?;
            }
        }
    }

    fn read(&mut self) -> Result<()> {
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
        let count = frames as usize * self.channels;
        let samples: &[f32] = if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
            self.silence.resize(count, 0.0);
            &self.silence
        } else {
            unsafe { std::slice::from_raw_parts(data.cast(), count) }
        };
        let captured = if position == 0 {
            self.clock
                .elapsed()
                .saturating_sub(samples_duration(frames as usize))
        } else {
            self.clock.since(position as i64)
        };
        let (replay, track) = (&self.replay, self.track);
        let encoded = self.encoder.push(samples, captured, |packet| {
            replay
                .lock()
                .expect("replay buffer is poisoned")
                .push_audio(track, packet);
        });
        unsafe { self.capture.ReleaseBuffer(frames) }?;
        encoded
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
