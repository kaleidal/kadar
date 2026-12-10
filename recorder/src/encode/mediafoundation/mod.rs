mod transform;

use std::{
    collections::VecDeque,
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
    time::Duration,
};

use anyhow::{Context, Result, anyhow};
use windows::Win32::{
    Graphics::Direct3D11::{ID3D11Device, ID3D11Texture2D},
    Media::MediaFoundation::*,
    System::Com::{COINIT_MULTITHREADED, CoInitializeEx},
};
use windows::core::Interface;

use super::{Codec, Packet, Quality, Settings};
use crate::{mp4::nal, windows::Agile};
use transform::{Output, Transform};

const SPS: u8 = 7;
const IDR: u8 = 5;
const TICK: u128 = 100;

pub struct Encoder {
    settings: Settings,
    free: Vec<usize>,
    finished: Receiver<usize>,
    frames: Option<Sender<(usize, Duration)>>,
    thread: Option<JoinHandle<()>>,
}

impl Encoder {
    pub fn new(
        device: &ID3D11Device,
        textures: &[ID3D11Texture2D],
        size: (u32, u32),
        framerate: u32,
        quality: Quality,
        sink: impl FnMut(Packet) + Send + 'static,
    ) -> Result<Self> {
        let settings = Settings::new(Codec::H264, size.0, size.1, framerate, quality);
        let (frames, pending) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let shared = Agile((device.clone(), textures.to_vec()));
        let thread = std::thread::Builder::new()
            .name("kadar-mf".into())
            .spawn(move || {
                let (device, textures) = shared.into_inner();
                let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                match Encoding::open(&device, &textures, &settings) {
                    Ok(mut encoding) => {
                        let _ = ready.send(Ok(()));
                        if let Err(error) = encoding.run(&pending, &done, sink) {
                            eprintln!("The video encoder stopped: {error:#}");
                        }
                    }
                    Err(error) => {
                        let _ = ready.send(Err(error));
                    }
                }
            })?;
        started.recv().context("the video encoder didn't start")??;
        Ok(Self {
            settings,
            free: (0..textures.len()).collect(),
            finished,
            frames: Some(frames),
            thread: Some(thread),
        })
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    pub fn acquire(&mut self) -> Option<usize> {
        self.free.extend(self.finished.try_iter());
        self.free.pop()
    }

    pub fn encode(&mut self, index: usize, pts: Duration) -> Result<()> {
        self.frames
            .as_ref()
            .expect("encoder is running")
            .send((index, pts))
            .map_err(|_| anyhow!("the video encoder stopped"))
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.frames = None;
        if let Some(thread) = self.thread.take() {
            thread.join().expect("Media Foundation thread panicked");
        }
    }
}

struct Encoding {
    transform: Transform,
    samples: Vec<IMFSample>,
    frame_duration: i64,
    keyframe_interval: u64,
    submitted: u64,
    in_flight: VecDeque<usize>,
    parameter_sets: Option<Vec<u8>>,
    _startup: Startup,
}

struct Startup;

impl Startup {
    fn new() -> Result<Self> {
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) }?;
        Ok(Self)
    }
}

impl Drop for Startup {
    fn drop(&mut self) {
        let _ = unsafe { MFShutdown() };
    }
}

impl Encoding {
    fn open(
        device: &ID3D11Device,
        textures: &[ID3D11Texture2D],
        settings: &Settings,
    ) -> Result<Self> {
        let startup = Startup::new()?;
        let transform = Transform::open(device, settings)?;
        let samples = textures
            .iter()
            .map(|texture| unsafe {
                let buffer = MFCreateDXGISurfaceBuffer(&ID3D11Texture2D::IID, texture, 0, false)?;
                buffer.SetCurrentLength(buffer.cast::<IMF2DBuffer>()?.GetContiguousLength()?)?;
                let sample = MFCreateSample()?;
                sample.AddBuffer(&buffer)?;
                Ok(sample)
            })
            .collect::<windows::core::Result<Vec<_>>>()?;
        Ok(Self {
            transform,
            samples,
            frame_duration: 10_000_000 / i64::from(settings.framerate),
            keyframe_interval: u64::from(settings.framerate),
            submitted: 0,
            in_flight: VecDeque::new(),
            parameter_sets: None,
            _startup: startup,
        })
    }

    fn run(
        &mut self,
        frames: &Receiver<(usize, Duration)>,
        done: &Sender<usize>,
        mut sink: impl FnMut(Packet),
    ) -> Result<()> {
        match self.transform.events.clone() {
            Some(events) => loop {
                let event = unsafe { events.GetEvent(MEDIA_EVENT_GENERATOR_GET_EVENT_FLAGS(0)) }?;
                let kind = MF_EVENT_TYPE(unsafe { event.GetType() }? as i32);
                if kind == METransformNeedInput {
                    let Ok(frame) = frames.recv() else {
                        return Ok(());
                    };
                    self.input(frame)?;
                } else if kind == METransformHaveOutput
                    && let Output::Sample(sample) = self.transform.output()?
                {
                    self.emit(&sample, done, &mut sink)?;
                }
            },
            None => {
                for frame in frames {
                    self.input(frame)?;
                    while let Output::Sample(sample) = self.transform.output()? {
                        self.emit(&sample, done, &mut sink)?;
                    }
                }
                Ok(())
            }
        }
    }

    fn input(&mut self, (index, pts): (usize, Duration)) -> Result<()> {
        let sample = &self.samples[index];
        unsafe {
            sample.SetSampleTime((pts.as_nanos() / TICK) as i64)?;
            sample.SetSampleDuration(self.frame_duration)?;
        }
        if self.submitted.is_multiple_of(self.keyframe_interval) {
            self.transform.force_keyframe();
        }
        self.submitted += 1;
        self.transform.input(sample)?;
        self.in_flight.push_back(index);
        Ok(())
    }

    fn emit(
        &mut self,
        sample: &IMFSample,
        done: &Sender<usize>,
        sink: &mut impl FnMut(Packet),
    ) -> Result<()> {
        let pts = Duration::from_nanos(unsafe { sample.GetSampleTime() }? as u64 * TICK as u64);
        let buffer = unsafe { sample.ConvertToContiguousBuffer() }?;
        let mut data = std::ptr::null_mut();
        let mut length = 0;
        unsafe { buffer.Lock(&mut data, None, Some(&mut length)) }?;
        let mut bytes = unsafe { std::slice::from_raw_parts(data, length as usize) }.to_vec();
        unsafe { buffer.Unlock() }?;
        let keyframe = nal::units(&bytes).any(|unit| unit[0] & 0x1f == IDR);
        if keyframe {
            bytes = self.with_parameter_sets(bytes)?;
        }
        sink(Packet {
            pts,
            data: bytes.into(),
            keyframe,
        });
        if let Some(index) = self.in_flight.pop_front() {
            let _ = done.send(index);
        }
        Ok(())
    }

    fn with_parameter_sets(&mut self, frame: Vec<u8>) -> Result<Vec<u8>> {
        if nal::units(&frame).any(|unit| unit[0] & 0x1f == SPS) {
            return Ok(frame);
        }
        if self.parameter_sets.is_none() {
            self.parameter_sets = Some(self.transform.sequence_header()?);
        }
        let mut complete = self
            .parameter_sets
            .clone()
            .expect("parameter sets were just read");
        complete.extend_from_slice(&frame);
        Ok(complete)
    }
}
