use std::{fs, path::PathBuf, sync::Mutex};

use sabine::{AppEnvironment, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;

pub const APP_ID: &str = "al.kaleid.Kadar";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Quality {
    Compact,
    Balanced,
    Best,
}

/// Which clips go up to the cloud on their own.
#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Backup {
    #[default]
    Off,
    /// Clips once they get a name of their own.
    Named,
    /// Every clip as soon as it's saved.
    Every,
}

impl From<Quality> for kadar_recorder::Quality {
    fn from(quality: Quality) -> Self {
        match quality {
            Quality::Compact => Self::Compact,
            Quality::Balanced => Self::Balanced,
            Quality::Best => Self::Best,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
    pub key: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub replay_seconds: u32,
    pub framerate: u32,
    pub quality: Quality,
    pub microphone: bool,
    pub start_at_login: bool,
    pub save_shortcut: Hotkey,
    pub record_shortcut: Hotkey,
    pub mark_shortcut: Hotkey,
    pub storage_limit: Option<u32>,
    pub backup: Backup,
    pub offload: bool,
    pub clips_folder: Option<String>,
    pub overlay: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            replay_seconds: 60,
            framerate: 60,
            quality: Quality::Balanced,
            microphone: true,
            start_at_login: true,
            save_shortcut: Hotkey {
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                key: "F8".into(),
            },
            record_shortcut: Hotkey {
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                key: "F9".into(),
            },
            mark_shortcut: Hotkey {
                ctrl: false,
                alt: false,
                shift: false,
                meta: false,
                key: "F7".into(),
            },
            storage_limit: None,
            backup: Backup::Off,
            offload: false,
            clips_folder: None,
            overlay: true,
        }
    }
}

impl Settings {
    pub fn records_like(&self, other: &Self) -> bool {
        self.replay_seconds == other.replay_seconds
            && self.framerate == other.framerate
            && self.quality == other.quality
            && self.microphone == other.microphone
            && self.clips_folder == other.clips_folder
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

pub fn store(settings: Settings) -> Result<(), CommandError> {
    let folder = data_folder();
    fs::create_dir_all(&folder)
        .and_then(|()| {
            fs::write(
                path(),
                serde_json::to_vec_pretty(&settings).expect("settings serialize"),
            )
        })
        .map_err(|error| CommandError::new(format!("Couldn't save your settings: {error}")))?;
    *CURRENT.lock().expect("settings lock is poisoned") = Some(settings);
    Ok(())
}
