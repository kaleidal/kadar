use std::{fs, path::PathBuf, sync::Mutex};

use sabine::{AppEnvironment, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;

pub const APP_ID: &str = "al.kaleid.Kadar";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Capture {
    Games,
    Always,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub capture: Capture,
    pub replay_seconds: u32,
    pub framerate: u32,
    pub microphone: bool,
    pub start_at_login: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            capture: Capture::Games,
            replay_seconds: 60,
            framerate: 60,
            microphone: true,
            start_at_login: true,
        }
    }
}

impl Settings {
    pub fn with_start_at_login(self, start_at_login: bool) -> Self {
        Self {
            start_at_login,
            ..self
        }
    }
}

static CURRENT: Mutex<Option<Settings>> = Mutex::new(None);

pub fn data_folder() -> PathBuf {
    AppEnvironment::current().app_data_dir(APP_ID)
}

fn path() -> PathBuf {
    data_folder().join("settings.json")
}

pub fn current() -> Settings {
    CURRENT
        .lock()
        .expect("settings lock is poisoned")
        .get_or_insert_with(|| {
            fs::read(path())
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default()
        })
        .clone()
}

pub fn store(settings: Settings) -> Result<(), BridgeError> {
    let folder = data_folder();
    fs::create_dir_all(&folder)
        .and_then(|()| {
            fs::write(
                path(),
                serde_json::to_vec_pretty(&settings).expect("settings serialize"),
            )
        })
        .map_err(|error| BridgeError::new(format!("Couldn't save your settings: {error}")))?;
    *CURRENT.lock().expect("settings lock is poisoned") = Some(settings);
    Ok(())
}
