mod recording;

use std::{sync::OnceLock, time::Duration};

use kadar_recorder::Recorder;
use sabine::{BridgeEvent, BridgeEventEmitter, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;
use tokio::sync::Mutex;

use crate::{
    desktop,
    games::{self, Game, GameInfo},
    library::{self, Clip},
    overlay::{self, Notice},
    settings::{self, Capture},
};
use recording::Recording;

pub use recording::{record_in_background, start_recording, stop_recording};

pub const STATE: BridgeEvent<ClipperState> = BridgeEvent::new("clipper.state");
pub const SAVED: BridgeEvent<Clip> = BridgeEvent::new("clipper.saved");

#[derive(Clone, Serialize, Type)]
pub struct ClipperState {
    capturing: bool,
    recording: Option<f64>,
    paused: bool,
    game: Option<GameInfo>,
    error: Option<String>,
}

#[derive(Deserialize, Type)]
pub struct Request {}

#[derive(Deserialize, Type)]
pub struct Pause {
    paused: bool,
}

#[derive(Default)]
struct Inner {
    recorder: Option<Recorder>,
    generation: u64,
    game: Option<Game>,
    window: Option<isize>,
    capturing: Option<isize>,
    paused: bool,
    recording: Option<Recording>,
    error: Option<String>,
}

pub struct Clipper {
    events: BridgeEventEmitter,
    inner: Mutex<Inner>,
}

static CLIPPER: OnceLock<Clipper> = OnceLock::new();

fn clipper() -> &'static Clipper {
    CLIPPER.get().expect("the clipper starts with the app")
}

pub fn launch(events: BridgeEventEmitter) {
    if CLIPPER
        .set(Clipper {
            events,
            inner: Mutex::new(Inner::default()),
        })
        .is_err()
    {
        return;
    }
    games::watch(|running| {
        sabine::async_runtime().spawn(async move {
            let clipper = clipper();
            let mut inner = clipper.inner.lock().await;
            inner.window = running.as_ref().and_then(|running| running.window);
            inner.game = running.map(|running| running.game);
            if let Err(error) = clipper.reconcile(&mut inner).await {
                eprintln!("Couldn't keep recording: {error}");
            }
        });
    });
    sabine::async_runtime().spawn(async {
        if let Err(error) = clipper().refresh().await {
            eprintln!("Couldn't keep recording: {error}");
        }
    });
}

pub fn save_in_background() {
    sabine::async_runtime().spawn(async {
        if let Err(error) = clipper().save(true).await {
            eprintln!("Couldn't save a clip: {}", error.message);
        }
    });
}

pub fn prune_in_background() {
    let Some(limit) = settings::current().storage_limit else {
        return;
    };
    sabine::async_runtime().spawn_blocking(move || match library::prune(limit) {
        Ok(removed) if !removed.is_empty() => {
            clipper().events.send(&library::PRUNED, &removed);
        }
        Ok(_) => {}
        Err(error) => eprintln!("{}", error.message),
    });
}

pub fn pause_in_background(paused: bool) {
    sabine::async_runtime().spawn(async move { set_paused(Pause { paused }).await });
}

pub async fn state(_: Request) -> Result<ClipperState, BridgeError> {
    let clipper = clipper();
    Ok(clipper.state(&*clipper.inner.lock().await))
}

pub async fn save(_: Request) -> Result<Clip, BridgeError> {
    clipper().save(false).await
}

pub async fn set_paused(request: Pause) -> Result<ClipperState, BridgeError> {
    let clipper = clipper();
    let mut inner = clipper.inner.lock().await;
    inner.paused = request.paused;
    clipper
        .reconcile(&mut inner)
        .await
        .map_err(BridgeError::new)?;
    Ok(clipper.state(&inner))
}

pub async fn configure(next: settings::Settings) -> Result<settings::Settings, BridgeError> {
    let previous = settings::current();
    settings::store(next.clone())?;
    if !previous.records_like(&next) {
        clipper().refresh().await.map_err(BridgeError::new)?;
    }
    if previous.storage_limit != next.storage_limit {
        prune_in_background();
    }
    Ok(next)
}

pub fn settings(_: Request) -> Result<settings::Settings, BridgeError> {
    Ok(settings::current())
}

pub async fn retry(_: Request) -> Result<ClipperState, BridgeError> {
    let clipper = clipper();
    clipper.refresh().await.map_err(BridgeError::new)?;
    Ok(clipper.state(&*clipper.inner.lock().await))
}

impl Clipper {
    async fn refresh(&self) -> Result<(), String> {
        let mut inner = self.inner.lock().await;
        self.close(&mut inner).await;
        self.reconcile(&mut inner).await
    }

    async fn save(&self, from_shortcut: bool) -> Result<Clip, BridgeError> {
        let inner = self.inner.lock().await;
        let recorder = inner
            .recorder
            .as_ref()
            .ok_or_else(|| BridgeError::new("Kadar isn't recording right now"))?;
        let path = recorder
            .save()
            .await
            .map_err(|error| BridgeError::new(format!("{error:#}")))?;
        library::tag(&path, inner.game.clone(), false)?;
        let clip = library::info(&path)?;
        self.events.send(&SAVED, &clip);
        prune_in_background();
        if from_shortcut {
            kadar_recorder::cue::saved();
            if let Some(game) = &inner.game {
                overlay::show(Notice::Saved, &game.name);
            }
        }
        Ok(clip)
    }

    async fn reconcile(&self, inner: &mut Inner) -> Result<(), String> {
        let settings = settings::current();
        let wanted = inner.recording.is_some()
            || (!inner.paused && (settings.capture == Capture::Always || inner.game.is_some()));
        if inner.capturing != inner.window {
            self.close(inner).await;
        }
        match (wanted, inner.recorder.take()) {
            (true, None) => match start(&settings, inner.window).await {
                Ok(recorder) => {
                    inner.capturing = inner.window;
                    inner.generation += 1;
                    let generation = inner.generation;
                    let ended = recorder.ended();
                    sabine::async_runtime().spawn(async move {
                        let result = ended.await;
                        clipper().ended(generation, result).await;
                    });
                    inner.recorder = Some(recorder);
                    inner.error = None;
                    if let Some(game) = &inner.game
                        && inner.recording.is_none()
                    {
                        overlay::show(Notice::Clipping, &game.name);
                    }
                }
                Err(error) => inner.error = Some(error),
            },
            (false, Some(recorder)) => {
                if let Err(error) = recorder.stop().await {
                    inner.error = Some(format!("{error:#}"));
                }
            }
            (_, recorder) => inner.recorder = recorder,
        }
        let resumed = self.resume_recording(inner).await;
        self.publish(inner);
        resumed
    }

    async fn close(&self, inner: &mut Inner) {
        if let Err(error) = self.save_recording(inner).await {
            eprintln!("Couldn't save the recording: {}", error.message);
        }
        if let Some(recorder) = inner.recorder.take()
            && let Err(error) = recorder.stop().await
        {
            eprintln!("The recorder stopped with an error: {error:#}");
        }
    }

    async fn ended(&self, generation: u64, result: anyhow::Result<()>) {
        let mut inner = self.inner.lock().await;
        if inner.generation != generation || inner.recorder.is_none() {
            return;
        }
        if let Err(error) = self.save_recording(&mut inner).await {
            eprintln!("Couldn't save the recording: {}", error.message);
        }
        inner.recorder = None;
        inner.recording = None;
        inner.error = result.err().map(|error| format!("{error:#}"));
        self.publish(&inner);
    }

    fn publish(&self, inner: &Inner) {
        desktop::update_tray(inner.paused, inner.recording.is_some());
        self.events.send(&STATE, &self.state(inner));
    }

    fn state(&self, inner: &Inner) -> ClipperState {
        ClipperState {
            capturing: inner.recorder.is_some(),
            recording: inner.recording.as_ref().map(Recording::started),
            paused: inner.paused,
            game: inner.game.as_ref().map(games::info),
            error: inner.error.clone(),
        }
    }
}

async fn start(settings: &settings::Settings, window: Option<isize>) -> Result<Recorder, String> {
    let settings = kadar_recorder::Settings {
        replay: Duration::from_secs(u64::from(settings.replay_seconds)),
        framerate: settings.framerate,
        quality: settings.quality.into(),
        microphone: settings.microphone,
        window,
        clips: library::folder().map_err(|error| error.message)?,
        state: settings::data_folder(),
    };
    Recorder::start(settings)
        .await
        .map_err(|error| format!("{error:#}"))
}
