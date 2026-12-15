use sabine::prelude::*;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{ClipperState, Request, clipper};
use crate::{
    games::{Game, Running},
    settings::APP_ID,
};

const PREFIX: &str = "window:";

/// A window someone can pick for Kadar to record when it didn't find their game.
#[derive(Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    title: String,
    app_id: String,
    handle: Option<String>,
}

#[derive(Deserialize, Type)]
pub struct Choose {
    window: Option<Window>,
}

pub async fn windows(_: Request) -> Result<Vec<Window>, CommandError> {
    let open = kadar_recorder::windows()
        .await
        .map_err(|error| CommandError::new(format!("Couldn't list your windows: {error:#}")))?;
    Ok(open
        .into_iter()
        .filter(|window| !window.title.trim().is_empty() && !window.app_id.starts_with(APP_ID))
        .map(|window| Window {
            title: window.title,
            app_id: window.app_id,
            handle: window.handle.map(|handle| handle.to_string()),
        })
        .collect())
}

pub async fn choose(request: Choose) -> Result<ClipperState, CommandError> {
    let clipper = clipper();
    let mut inner = clipper.inner.lock().await;
    inner.chosen = request.window.map(running);
    clipper
        .reconcile(&mut inner)
        .await
        .map_err(CommandError::new)?;
    Ok(clipper.state(&inner))
}

fn running(window: Window) -> Running {
    let key = if window.app_id.is_empty() {
        &window.title
    } else {
        &window.app_id
    };
    Running {
        game: Game {
            id: format!("{PREFIX}{}", key.to_lowercase()),
            name: window.title.trim().to_owned(),
        },
        window: window.handle.and_then(|handle| handle.parse().ok()),
        program: Some(window.app_id).filter(|app_id| !app_id.is_empty()),
        anti_cheat: None,
    }
}
