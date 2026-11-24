pub(crate) mod audio;
mod capture;
mod format;
mod gpu;
mod pipeline;
mod portal;
mod video;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use anyhow::{Result, anyhow};
use tokio::sync::watch;

use crate::{clip::Clips, replay::Replay, settings::Settings};
use portal::Screen;

type Outcome = Option<Result<(), String>>;

pub struct Session {
    screen: Screen,
    clips: Clips,
    quit: pipewire::channel::Sender<()>,
    outcome: watch::Receiver<Outcome>,
}

impl Session {
    pub async fn start(settings: Settings) -> Result<Self> {
        let replay = Arc::new(Mutex::new(Replay::new(settings.replay)));
        let (snapshots, snapshot_requests) = pipewire::channel::channel();
        let clips = Clips {
            replay: replay.clone(),
            folder: settings.clips.clone(),
            length: settings.replay,
            snapshot: Arc::new(move |reply| {
                let _ = snapshots.send(reply);
            }),
        };
        let (screen, source) = Screen::share(&settings.state).await?;
        let (quit, quitting) = pipewire::channel::channel();
        let capture = capture::Capture {
            screen: source,
            framerate: settings.framerate,
            quality: settings.quality,
            microphone: settings.microphone,
            replay,
            snapshots: snapshot_requests,
        };
        let (report, outcome) = watch::channel(None);
        std::thread::Builder::new()
            .name("kadar-capture".into())
            .spawn(move || {
                let result = capture::run(capture, quitting).map_err(|error| format!("{error:#}"));
                report.send_replace(Some(result));
            })?;
        Ok(Self {
            screen,
            clips,
            quit,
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
        let _ = self.quit.send(());
        let captured = self.ended().await;
        self.screen.stop().await?;
        captured
    }
}
