mod audio;
mod capture;
mod clock;
mod game;
mod gpu;
mod list;
mod pipeline;
mod repeat;
mod window;

use std::sync::{Arc, Mutex, OnceLock};

use anyhow::{Result, anyhow};
use tokio::sync::watch;
use windows::Win32::System::Com::CoIncrementMTAUsage;

use crate::{
    output::{Clips, Output},
    settings::Settings,
};
use audio::{Audio, Input};
use capture::Capture;
use clock::Clock;
use gpu::Gpu;
use pipeline::Pipeline;
use repeat::Repeater;
use window::Window;

pub use list::windows;

type Outcome = Option<Result<(), String>>;

pub struct Agile<T>(pub T);

impl<T> Agile<T> {
    pub fn get(&self) -> &T {
        &self.0
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

unsafe impl<T> Send for Agile<T> {}
unsafe impl<T> Sync for Agile<T> {}

#[derive(Clone)]
pub struct Report(Arc<watch::Sender<Outcome>>);

impl Report {
    pub fn fail(&self, error: anyhow::Error) {
        self.settle(Err(format!("{error:#}")));
    }

    pub fn finish(&self) {
        self.settle(Ok(()));
    }

    fn settle(&self, result: Result<(), String>) {
        self.0.send_if_modified(|outcome| {
            let unsettled = outcome.is_none();
            if unsettled {
                *outcome = Some(result);
            }
            unsettled
        });
    }
}

/// Keeps the process's multithreaded COM apartment alive for good, so the
/// capture objects Windows hands out stay valid after the threads that
/// joined it, such as the audio threads, leave.
fn join_apartment() -> Result<()> {
    static JOINED: OnceLock<windows::core::Result<()>> = OnceLock::new();
    JOINED
        .get_or_init(|| unsafe { CoIncrementMTAUsage() }.map(drop))
        .clone()
        .map_err(Into::into)
}

enum Video {
    Window { _window: Window },
    Monitor { _capture: Capture },
}

struct Sources {
    _video: Video,
    _repeater: Repeater,
    _audio: Audio,
}

pub struct Session {
    clips: Clips,
    sources: Agile<Sources>,
    blind: watch::Receiver<bool>,
    report: Report,
    outcome: watch::Receiver<Outcome>,
}

impl Session {
    pub async fn start(settings: Settings) -> Result<Self> {
        join_apartment()?;
        let output = Arc::new(Mutex::new(Output::new(settings.replay)));
        let (report, outcome) = watch::channel(None);
        let report = Report(Arc::new(report));
        let clock = Clock::start();
        let gpu = Gpu::new()?;
        let device = gpu.capture.clone();
        let pipeline = Arc::new(Mutex::new(Pipeline::new(
            gpu,
            settings.framerate,
            output.clone(),
            settings.quality,
        )?));
        let clips = Clips {
            output: output.clone(),
            folder: settings.clips.clone(),
            length: settings.replay,
            snapshot: Arc::new({
                let pipeline = Agile(pipeline.clone());
                move |reply| match pipeline
                    .0
                    .lock()
                    .expect("capture pipeline is poisoned")
                    .thumbnail()
                {
                    Ok(Some(thumbnail)) => {
                        let _ = reply.send(thumbnail);
                    }
                    Ok(None) => {}
                    Err(error) => eprintln!("Couldn't capture a thumbnail: {error:#}"),
                }
            }),
        };
        let inputs = Input::everything(settings.window, settings.microphone);
        let audio = Audio::start(&inputs, &output, clock, &report)?;
        let repeater =
            Repeater::start(pipeline.clone(), clock, settings.framerate, report.clone())?;
        let (blind, blinded) = watch::channel(false);
        let mut capture = Capture::new(settings.window, device, pipeline, clock, report.clone())?;
        let video = match settings.window {
            Some(handle) => Video::Window {
                _window: Window::start(
                    handle,
                    capture,
                    blind,
                    settings.game_capture,
                    settings.framerate,
                )?,
            },
            None => {
                capture.enable(true)?;
                Video::Monitor { _capture: capture }
            }
        };
        let sources = Sources {
            _video: video,
            _repeater: repeater,
            _audio: audio,
        };
        Ok(Self {
            clips,
            sources: Agile(sources),
            blind: blinded,
            report,
            outcome,
        })
    }

    pub fn clips(&self) -> &Clips {
        &self.clips
    }

    pub fn blind(&self) -> watch::Receiver<bool> {
        self.blind.clone()
    }

    pub fn ended(&self) -> impl Future<Output = Result<()>> + Send + 'static {
        let mut outcome = self.outcome.clone();
        async move {
            let outcome = outcome.wait_for(Option::is_some).await?.clone();
            outcome
                .expect("waited for an outcome")
                .map_err(|error| anyhow!(error))
        }
    }

    pub async fn stop(self) -> Result<()> {
        drop(self.sources);
        self.report.finish();
        let outcome = self.outcome.borrow().clone();
        outcome
            .expect("the recording was just finished")
            .map_err(|error| anyhow!(error))
    }
}
