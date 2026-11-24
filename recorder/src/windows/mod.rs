mod audio;
mod capture;
mod clock;
mod gpu;
mod pipeline;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use anyhow::{Result, anyhow};
use tokio::sync::watch;

use crate::{clip::Clips, replay::Replay, settings::Settings};
use audio::{Audio, Input};
use capture::Capture;
use clock::Clock;
use gpu::Gpu;
use pipeline::Pipeline;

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

pub struct Session {
    clips: Clips,
    sources: Agile<(Capture, Audio)>,
    report: Report,
    outcome: watch::Receiver<Outcome>,
}

impl Session {
    pub async fn start(settings: Settings) -> Result<Self> {
        let replay = Arc::new(Mutex::new(Replay::new(settings.replay)));
        let (report, outcome) = watch::channel(None);
        let report = Report(Arc::new(report));
        let clock = Clock::start();
        let gpu = Gpu::new()?;
        let device = gpu.capture.clone();
        let pipeline = Arc::new(Mutex::new(Pipeline::new(
            gpu,
            settings.framerate,
            settings.quality,
            replay.clone(),
        )?));
        let clips = Clips {
            replay: replay.clone(),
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
        let mut inputs = vec![Input::Desktop];
        if settings.microphone {
            inputs.push(Input::Microphone);
        }
        let audio = Audio::start(&inputs, &replay, clock, &report)?;
        let capture = Capture::start(settings.window, device, pipeline, clock, report.clone())?;
        Ok(Self {
            clips,
            sources: Agile((capture, audio)),
            report,
            outcome,
        })
    }

    pub async fn save(&self) -> Result<PathBuf> {
        self.clips.save().await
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
