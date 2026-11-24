use std::{sync::OnceLock, time::Duration};

use kadar_recorder::Recorder;
use sabine::{BridgeEvent, BridgeEventEmitter, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;
use tokio::sync::Mutex;

use crate::{
    games::{self, Game, GameInfo, Running},
    library::{self, Clip},
    overlay::{self, Notice},
    settings::{self, Capture},
};

pub const STATE: BridgeEvent<ClipperState> = BridgeEvent::new("clipper.state");
pub const SAVED: BridgeEvent<Clip> = BridgeEvent::new("clipper.saved");

#[derive(Clone, Serialize, Type)]
pub struct ClipperState {
    recording: bool,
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
    running: Option<Running>,
    capturing: Option<Running>,
    resuming: bool,
    paused: bool,
    error: Option<String>,
}

impl Inner {
    fn game(&self) -> Option<&Game> {
        self.running.as_ref().map(|running| &running.game)
    }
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
            inner.running = running;
            clipper.reconcile(&mut inner).await;
        });
    });
    sabine::async_runtime().spawn(async { clipper().refresh().await });
}

pub fn save_in_background() {
    sabine::async_runtime().spawn(async {
        if let Err(error) = clipper().save(true).await {
            eprintln!("Couldn't save a clip: {}", error.message);
        }
    });
}

pub fn pause_in_background(paused: bool) {
    sabine::async_runtime().spawn(async move { set_paused(Pause { paused }).await });
}

fn resume_in_background() {
    sabine::async_runtime().spawn(async {
        let clipper = clipper();
        clipper.reconcile(&mut *clipper.inner.lock().await).await;
    });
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
    clipper.reconcile(&mut inner).await;
    Ok(clipper.state(&inner))
}

pub async fn configure(next: settings::Settings) -> Result<settings::Settings, BridgeError> {
    let previous = settings::current();
    settings::store(next.clone())?;
    if previous.with_start_at_login(next.start_at_login) != next {
        clipper().refresh().await;
    }
    Ok(next)
}

pub fn settings(_: Request) -> Result<settings::Settings, BridgeError> {
    Ok(settings::current())
}

pub async fn retry(_: Request) -> Result<ClipperState, BridgeError> {
    let clipper = clipper();
    clipper.refresh().await;
    Ok(clipper.state(&*clipper.inner.lock().await))
}

impl Clipper {
    pub async fn refresh(&self) {
        let mut inner = self.inner.lock().await;
        if let Some(recorder) = inner.recorder.take()
            && let Err(error) = recorder.stop().await
        {
            eprintln!("The recorder stopped with an error: {error:#}");
        }
        self.reconcile(&mut inner).await;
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
        library::tag(&path, inner.game().cloned())?;
        let clip = library::info(&path)?;
        self.events.send(&SAVED, &clip);
        if from_shortcut {
            kadar_recorder::cue::saved();
            if let Some(game) = inner.game() {
                overlay::show(Notice::Saved, &game.name);
            }
        }
        Ok(clip)
    }

    async fn reconcile(&self, inner: &mut Inner) {
        let settings = settings::current();
        let resuming = std::mem::take(&mut inner.resuming);
        let wanted =
            !inner.paused && (settings.capture == Capture::Always || inner.running.is_some());
        if inner.capturing != inner.running
            && let Some(recorder) = inner.recorder.take()
            && let Err(error) = recorder.stop().await
        {
            eprintln!("The recorder stopped with an error: {error:#}");
        }
        match (wanted, inner.recorder.take()) {
            (true, None) => match start(&settings, inner.running.as_ref()).await {
                Ok(recorder) => {
                    inner.capturing = inner.running.clone();
                    inner.generation += 1;
                    let generation = inner.generation;
                    let ended = recorder.ended();
                    sabine::async_runtime().spawn(async move {
                        let result = ended.await;
                        clipper().ended(generation, result).await;
                    });
                    inner.recorder = Some(recorder);
                    inner.error = None;
                    if !resuming && let Some(game) = inner.game() {
                        overlay::show(Notice::Recording, &game.name);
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
        self.events.send(&STATE, &self.state(inner));
    }

    async fn ended(&self, generation: u64, result: anyhow::Result<()>) {
        let mut inner = self.inner.lock().await;
        if inner.generation != generation || inner.recorder.is_none() {
            return;
        }
        inner.recorder = None;
        match result {
            Ok(()) => {
                if let Some(running) = &mut inner.running {
                    running.window = None;
                }
                inner.error = None;
                inner.resuming = true;
                resume_in_background();
            }
            Err(error) => {
                inner.error = Some(format!("{error:#}"));
                self.events.send(&STATE, &self.state(&inner));
            }
        }
    }

    fn state(&self, inner: &Inner) -> ClipperState {
        ClipperState {
            recording: inner.recorder.is_some(),
            paused: inner.paused,
            game: inner.game().map(games::info),
            error: inner.error.clone(),
        }
    }
}

async fn start(
    settings: &settings::Settings,
    running: Option<&Running>,
) -> Result<Recorder, String> {
    let settings = kadar_recorder::Settings {
        replay: Duration::from_secs(u64::from(settings.replay_seconds)),
        framerate: settings.framerate,
        microphone: settings.microphone,
        window: running.and_then(|running| running.window),
        game: running.and_then(|running| {
            Some(kadar_recorder::Game {
                steam_app: running.game.steam_app()?,
                name: running.game.name.clone(),
            })
        }),
        clips: library::folder().map_err(|error| error.message)?,
        state: settings::data_folder(),
    };
    Recorder::start(settings)
        .await
        .map_err(|error| format!("{error:#}"))
}
