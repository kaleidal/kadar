use std::time::{SystemTime, UNIX_EPOCH};

use sabine::prelude::*;

use super::{Clipper, ClipperState, Inner, Request, SAVED, clipper};
use crate::{
    library,
    overlay::{self, Notice},
};

pub struct Recording {
    started: f64,
    writing: bool,
}

impl Recording {
    pub fn started(&self) -> f64 {
        self.started
    }
}

pub fn record_in_background() {
    sabine::async_runtime().spawn(async {
        let clipper = clipper();
        let recording = clipper.inner.lock().await.recording.is_some();
        let result = if recording {
            clipper.stop_recording(true).await
        } else {
            clipper.start_recording(true).await
        };
        if let Err(error) = result {
            eprintln!("Couldn't record: {}", error.message);
        }
    });
}

pub async fn start_recording(_: Request) -> Result<ClipperState, BridgeError> {
    clipper().start_recording(false).await
}

pub async fn stop_recording(_: Request) -> Result<ClipperState, BridgeError> {
    clipper().stop_recording(false).await
}

impl Clipper {
    async fn start_recording(&self, from_shortcut: bool) -> Result<ClipperState, BridgeError> {
        let mut inner = self.inner.lock().await;
        if inner.recording.is_some() {
            return Err(BridgeError::new("Kadar is already recording"));
        }
        if inner.running.is_none() {
            return Err(BridgeError::new("Open a game to record it"));
        }
        let started = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |since| since.as_millis() as f64);
        inner.recording = Some(Recording {
            started,
            writing: false,
        });
        let started = self.reconcile(&mut inner).await;
        if let Some(error) = started.err().or_else(|| inner.error.clone()) {
            inner.recording = None;
            self.reconcile(&mut inner).await.map_err(BridgeError::new)?;
            return Err(BridgeError::new(error));
        }
        if from_shortcut {
            overlay::show(Notice::Recording, &game_name(&inner));
        }
        Ok(self.state(&inner))
    }

    async fn stop_recording(&self, from_shortcut: bool) -> Result<ClipperState, BridgeError> {
        let mut inner = self.inner.lock().await;
        if inner.recording.is_none() {
            return Err(BridgeError::new("Kadar isn't recording"));
        }
        if from_shortcut {
            kadar_recorder::cue::saved();
            overlay::show(Notice::Recorded, &game_name(&inner));
        }
        let saved = self.save_recording(&mut inner).await;
        inner.recording = None;
        self.reconcile(&mut inner).await.map_err(BridgeError::new)?;
        saved?;
        Ok(self.state(&inner))
    }

    pub(super) async fn resume_recording(&self, inner: &mut Inner) -> Result<(), String> {
        let Inner {
            recorder: Some(recorder),
            recording: Some(recording),
            running,
            ..
        } = inner
        else {
            return Ok(());
        };
        if recording.writing {
            return Ok(());
        }
        let started = match recorder.start_recording().await {
            Ok(path) => library::tag(
                &path,
                running.as_ref().map(|running| running.game.clone()),
                true,
            )
            .map_err(|error| error.message),
            Err(error) => Err(format!("{error:#}")),
        };
        match started {
            Ok(()) => recording.writing = true,
            Err(_) => inner.recording = None,
        }
        started
    }

    pub(super) async fn save_recording(&self, inner: &mut Inner) -> Result<(), BridgeError> {
        let Inner {
            recorder: Some(recorder),
            recording: Some(recording),
            running,
            ..
        } = inner
        else {
            return Ok(());
        };
        if !recording.writing {
            return Ok(());
        }
        recording.writing = false;
        let parts = recorder
            .stop_recording()
            .await
            .map_err(|error| BridgeError::new(format!("{error:#}")))?;
        let game = running.as_ref().map(|running| running.game.clone());
        for part in parts {
            library::tag(&part, game.clone(), true)?;
            self.events.send(&SAVED, &library::info(&part)?);
        }
        Ok(())
    }
}

fn game_name(inner: &Inner) -> String {
    inner
        .game()
        .map(|game| game.name.clone())
        .unwrap_or_default()
}
