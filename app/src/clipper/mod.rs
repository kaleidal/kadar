#[cfg(target_os = "windows")]
mod blind;
mod chosen;
#[cfg(target_os = "windows")]
mod game_capture;
mod recording;

use std::{sync::OnceLock, time::Duration};

use kadar_recorder::Recorder;
use sabine::{AppEvent, BridgeEventEmitter, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;
use tokio::sync::Mutex;

use crate::{
    desktop,
    games::{self, Game, GameInfo, Running},
    library::{self, Clip},
    overlay::{self, Notice},
    settings,
};
use recording::Recording;

pub use chosen::{choose, windows};
pub use recording::{
    mark, mark_in_background, record_in_background, start_recording, stop_recording,
};

const OVERLAY_DELAY: Duration = Duration::from_secs(3);

pub const STATE: AppEvent<ClipperState> = AppEvent::new("clipper.state");
pub const SAVED: AppEvent<Clip> = AppEvent::new("clipper.saved");

#[derive(Clone, Serialize, Type)]
pub struct ClipperState {
    capturing: bool,
    seen: bool,
    recording: Option<f64>,
    marks: u32,
    paused: bool,
    game: Option<GameInfo>,
    /// Whether the game is a window picked by hand rather than one Kadar found.
    chosen: bool,
    blind: Option<Blind>,
    error: Option<String>,
}

#[derive(Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Blind {
    anti_cheat: Option<String>,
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
    chosen: Option<Running>,
    capturing: Option<Running>,
    resuming: bool,
    seen: bool,
    paused: bool,
    recording: Option<Recording>,
    blind: bool,
    error: Option<String>,
}

impl Inner {
    fn target(&self) -> Option<&Running> {
        self.chosen.as_ref().or(self.running.as_ref())
    }

    fn game(&self) -> Option<&Game> {
        self.target().map(|running| &running.game)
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

fn resume_in_background() {
    sabine::async_runtime().spawn(async {
        let clipper = clipper();
        if let Err(error) = clipper.reconcile(&mut *clipper.inner.lock().await).await {
            eprintln!("Couldn't keep recording: {error}");
        }
    });
}

pub fn pause_in_background(paused: bool) {
    sabine::async_runtime().spawn(async move { set_paused(Pause { paused }).await });
}

pub async fn state(_: Request) -> Result<ClipperState, CommandError> {
    let clipper = clipper();
    Ok(clipper.state(&*clipper.inner.lock().await))
}

pub async fn save(_: Request) -> Result<Clip, CommandError> {
    clipper().save(false).await
}

pub async fn set_paused(request: Pause) -> Result<ClipperState, CommandError> {
    let clipper = clipper();
    let mut inner = clipper.inner.lock().await;
    inner.paused = request.paused;
    clipper
        .reconcile(&mut inner)
        .await
        .map_err(CommandError::new)?;
    Ok(clipper.state(&inner))
}

pub async fn configure(next: settings::Settings) -> Result<settings::Settings, CommandError> {
    let previous = settings::current();
    settings::store(next.clone())?;
    if !previous.records_like(&next) {
        clipper().refresh().await.map_err(CommandError::new)?;
    }
    if previous.storage_limit != next.storage_limit {
        prune_in_background();
    }
    Ok(next)
}

pub fn settings(_: Request) -> Result<settings::Settings, CommandError> {
    Ok(settings::current())
}

pub async fn retry(_: Request) -> Result<ClipperState, CommandError> {
    let clipper = clipper();
    clipper.refresh().await.map_err(CommandError::new)?;
    Ok(clipper.state(&*clipper.inner.lock().await))
}

impl Clipper {
    async fn refresh(&self) -> Result<(), String> {
        let mut inner = self.inner.lock().await;
        self.close(&mut inner).await;
        self.reconcile(&mut inner).await
    }

    async fn save(&self, from_shortcut: bool) -> Result<Clip, CommandError> {
        let inner = self.inner.lock().await;
        let recorder = inner
            .recorder
            .as_ref()
            .ok_or_else(|| CommandError::new("Kadar isn't recording right now"))?;
        if !inner.seen {
            return Err(CommandError::new(match inner.game() {
                Some(game) => format!("Kadar hasn't seen {} on screen yet", game.name),
                None => "Kadar hasn't captured anything yet".into(),
            }));
        }
        if from_shortcut {
            kadar_recorder::cue::saved();
            if let Some(game) = inner.game() {
                overlay::show(Notice::Saved, &game.name);
            }
        }
        let path = recorder
            .save()
            .await
            .map_err(|error| CommandError::new(format!("{error:#}")))?;
        library::tag(&path, inner.game().cloned(), false)?;
        let clip = library::info(&path)?;
        self.events.send(&SAVED, &clip);
        prune_in_background();
        Ok(clip)
    }

    async fn reconcile(&self, inner: &mut Inner) -> Result<(), String> {
        let settings = settings::current();
        let resuming = std::mem::take(&mut inner.resuming);
        let wanted = inner.recording.is_some() || (!inner.paused && inner.target().is_some());
        if inner.capturing.as_ref() != inner.target() {
            self.close(inner).await;
        }
        match (wanted, inner.recorder.take()) {
            (true, None) => match start(&settings, inner.target()).await {
                Ok(recorder) => {
                    inner.capturing = inner.target().cloned();
                    inner.generation += 1;
                    let generation = inner.generation;
                    let ended = recorder.ended();
                    sabine::async_runtime().spawn(async move {
                        let result = ended.await;
                        clipper().ended(generation, result).await;
                    });
                    inner.seen = false;
                    inner.blind = false;
                    #[cfg(target_os = "windows")]
                    blind::watch(&recorder, generation);
                    let first_frame = recorder.first_frame();
                    let announce = !resuming && inner.target().is_some();
                    sabine::async_runtime().spawn(async move {
                        first_frame.await;
                        clipper().saw(generation).await;
                        if announce {
                            tokio::time::sleep(OVERLAY_DELAY).await;
                            clipper().announce(generation).await;
                        }
                    });
                    inner.recorder = Some(recorder);
                    inner.error = None;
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

    async fn saw(&self, generation: u64) {
        let mut inner = self.inner.lock().await;
        if inner.generation == generation {
            inner.seen = true;
            self.publish(&inner);
        }
    }

    #[cfg(target_os = "windows")]
    async fn blind(&self, generation: u64, blind: bool) {
        let mut inner = self.inner.lock().await;
        if inner.generation != generation || inner.blind == blind {
            return;
        }
        inner.blind = blind;
        if blind && let Some(game) = inner.game() {
            overlay::show(Notice::Blind, &game.name);
        }
        self.publish(&inner);
    }

    async fn announce(&self, generation: u64) {
        let inner = self.inner.lock().await;
        if inner.generation == generation
            && inner.recorder.is_some()
            && inner.recording.is_none()
            && desktop::save_bound()
            && let Some(game) = inner.game()
        {
            overlay::show(Notice::Clipping, &game.name);
        }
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
        match result {
            Ok(()) => {
                if inner.chosen.take().is_none()
                    && let Some(running) = &mut inner.running
                {
                    running.window = None;
                }
                inner.error = None;
                inner.resuming = true;
                self.publish(&inner);
                resume_in_background();
            }
            Err(error) => {
                inner.error = Some(format!("{error:#}"));
                self.publish(&inner);
            }
        }
    }

    fn publish(&self, inner: &Inner) {
        desktop::update_tray(inner.paused, inner.recording.is_some());
        self.events.send(&STATE, &self.state(inner));
    }

    fn state(&self, inner: &Inner) -> ClipperState {
        ClipperState {
            capturing: inner.recorder.is_some(),
            seen: inner.seen,
            recording: inner.recording.as_ref().map(Recording::started),
            marks: inner.recording.as_ref().map_or(0, Recording::marks),
            paused: inner.paused,
            game: inner.game().map(games::info),
            chosen: inner.chosen.is_some(),
            blind: (inner.blind && inner.recorder.is_some()).then(|| Blind {
                anti_cheat: inner
                    .target()
                    .and_then(|running| running.anti_cheat)
                    .map(String::from),
            }),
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
        quality: settings.quality.into(),
        microphone: settings.microphone,
        window: running.and_then(|running| running.window),
        #[cfg(target_os = "windows")]
        game_capture: running.and_then(game_capture::files),
        #[cfg(target_os = "linux")]
        game_capture: None,
        game: running.map(|running| kadar_recorder::Game {
            name: running.game.name.clone(),
            app_ids: running
                .game
                .steam_app()
                .map(|app| format!("steam_app_{app}"))
                .into_iter()
                .chain(running.program.clone())
                .collect(),
        }),
        clips: library::folder().map_err(|error| error.message)?,
        state: settings::data_folder(),
    };
    Recorder::start(settings)
        .await
        .map_err(|error| format!("{error:#}"))
}
