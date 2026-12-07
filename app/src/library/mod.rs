pub mod export;
#[cfg(target_os = "windows")]
pub mod medal;
pub mod preview;
#[cfg(not(target_os = "windows"))]
pub mod medal {
    use sabine::{BridgeEvent, BridgeEventEmitter, prelude::*};
    use serde::{Deserialize, Serialize};
    use specta::Type;

    pub const PROGRESS: BridgeEvent<MedalProgress> = BridgeEvent::new("library.medalProgress");
    pub const FINISHED: BridgeEvent<MedalFinished> = BridgeEvent::new("library.medalFinished");

    #[derive(Deserialize, Type)]
    pub struct Request {}

    #[derive(Deserialize, Type)]
    pub struct Cancel {}

    #[derive(Serialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct MedalPlan {
        copy: u32,
        download: u32,
        download_seconds: f64,
        already: u32,
        running: bool,
        progress: Option<MedalProgress>,
    }

    #[derive(Clone, Serialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct Imported {
        imported: u32,
        downloaded: u32,
        already: u32,
        refused: u32,
        failed: u32,
        cancelled: bool,
    }

    #[derive(Clone, Serialize, Type)]
    pub struct MedalProgress {
        done: u32,
        total: u32,
        name: String,
        part: f64,
    }

    #[derive(Clone, Serialize, Type)]
    pub struct MedalFinished {
        imported: Option<Imported>,
        error: Option<String>,
    }

    pub fn launch(_: BridgeEventEmitter) {}

    pub async fn preflight(_: Request) -> Result<MedalPlan, BridgeError> {
        Err(BridgeError::new("Importing from Medal works on Windows"))
    }

    pub fn import(_: Request) -> Result<(), BridgeError> {
        Err(BridgeError::new("Importing from Medal works on Windows"))
    }

    pub fn cancel(_: Cancel) -> Result<(), BridgeError> {
        Ok(())
    }
}
mod probe;
mod sidecar;
mod storage;

pub use probe::{AudioTrack, read as measure};

use std::{
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use sabine::{BridgeEvent, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::games::{self, Game, GameInfo};

const EXTENSION: &str = "mp4";

pub const PRUNED: BridgeEvent<Vec<String>> = BridgeEvent::new("library.pruned");

#[derive(Clone, Copy, Serialize, Deserialize, Type)]
pub struct Span {
    start: f64,
    end: f64,
    /// Where the span starts in the edited clip. Edits saved before spans
    /// could sit apart leave it out, and their spans follow one another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<f64>,
}

#[derive(Clone, Serialize, Deserialize, Type)]
pub struct Edit {
    segments: Vec<Span>,
    volumes: Vec<f64>,
}

#[derive(Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Upload {
    pub id: String,
    pub url: String,
    pub expires_at: Option<f64>,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
    path: String,
    name: String,
    recorded_at: f64,
    duration: f64,
    width: u32,
    height: u32,
    size: f64,
    thumbnail: Option<String>,
    edit: Option<Edit>,
    game: Option<GameInfo>,
    audio_tracks: Vec<AudioTrack>,
    recording: bool,
    upload: Option<Upload>,
}

#[derive(Serialize, Type)]
pub struct Library {
    folder: String,
    clips: Vec<Clip>,
}

#[derive(Deserialize, Type)]
pub struct List {}

#[derive(Deserialize, Type)]
pub struct Rename {
    path: String,
    name: String,
}

#[derive(Deserialize, Type)]
pub struct Remove {
    path: String,
}

#[derive(Deserialize, Type)]
pub struct SetEdit {
    path: String,
    edit: Option<Edit>,
}

pub fn folder() -> Result<PathBuf, BridgeError> {
    Ok(dirs::video_dir()
        .ok_or_else(|| BridgeError::new("There's no Videos folder"))?
        .join("Kadar"))
}

pub fn list(_: List) -> Result<Library, BridgeError> {
    let folder = folder()?;
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Library {
                folder: folder.to_string_lossy().into_owned(),
                clips: Vec::new(),
            });
        }
        Err(error) => return Err(failed("Couldn't read your clips", error)),
    };
    let mut clips: Vec<Clip> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == EXTENSION)
        })
        .filter_map(|path| info(&path).ok())
        .collect();
    clips.sort_by(|first, second| second.recorded_at.total_cmp(&first.recorded_at));
    Ok(Library {
        folder: folder.to_string_lossy().into_owned(),
        clips,
    })
}

pub fn rename(request: Rename) -> Result<Clip, BridgeError> {
    let from = clip_path(&request.path)?;
    let name = request.name.trim();
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
        return Err(BridgeError::new("That name can't be used for a file"));
    }
    let to = from.with_file_name(format!("{name}.{EXTENSION}"));
    if to == from {
        return info(&from);
    }
    if to.exists() {
        return Err(BridgeError::new("Another clip already has that name"));
    }
    fs::rename(&from, &to).map_err(|error| failed("Couldn't rename the clip", error))?;
    sidecar::rename(&from, &to)
        .map_err(|error| failed("Couldn't rename the clip's thumbnail", error))?;
    info(&to)
}

pub fn remove(request: Remove) -> Result<(), BridgeError> {
    let path = clip_path(&request.path)?;
    trash::delete(&path).map_err(|error| {
        BridgeError::new(format!("Couldn't move the clip to the trash: {error}"))
    })?;
    sidecar::delete(&path).map_err(|error| failed("Couldn't remove the clip's thumbnail", error))
}

pub fn set_edit(request: SetEdit) -> Result<(), BridgeError> {
    let path = clip_path(&request.path)?;
    let notes = sidecar::Notes {
        edit: request.edit,
        ..sidecar::notes(&path)
    };
    sidecar::write_notes(&path, &notes).map_err(|error| failed("Couldn't save the edit", error))
}

/// How much the clips folder takes up, counted the way the storage limit
/// counts it, and the drive it sits on.
#[derive(Serialize, Type)]
pub struct Storage {
    clips: f64,
    exports: f64,
    /// Thumbnails, edits and anything else Kadar keeps beside the clips.
    other: f64,
    drive: Option<Drive>,
}

#[derive(Serialize, Type)]
pub struct Drive {
    free: f64,
    total: f64,
}

pub async fn storage(_: List) -> Result<Storage, BridgeError> {
    let folder = folder()?;
    tokio::task::spawn_blocking(move || {
        let usage = match storage::usage(&folder) {
            Ok(usage) => usage,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => storage::Usage::default(),
            Err(error) => return Err(failed("Couldn't measure the clips folder", error)),
        };
        let drive = storage::drive(
            folder
                .ancestors()
                .find(|path| path.exists())
                .unwrap_or(&folder),
        );
        Ok(Storage {
            clips: usage.clips as f64,
            exports: usage.exports as f64,
            other: usage.other as f64,
            drive: drive.map(|drive| Drive {
                free: drive.free as f64,
                total: drive.total as f64,
            }),
        })
    })
    .await
    .map_err(|error| BridgeError::new(format!("Couldn't measure the clips folder: {error}")))?
}

pub fn prune(limit_gigabytes: u32) -> Result<Vec<String>, BridgeError> {
    let folder = folder()?;
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let removed = storage::prune(&folder, limit_gigabytes)
        .map_err(|error| failed("Couldn't move old clips to the trash", error))?;
    Ok(removed
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}

pub fn tag(path: &Path, game: Option<Game>, recording: bool) -> Result<(), BridgeError> {
    let notes = sidecar::Notes {
        game,
        recording,
        ..sidecar::notes(path)
    };
    sidecar::write_notes(path, &notes)
        .map_err(|error| failed("Couldn't note the clip's game", error))
}

/// Remembers the link a clip was shared at, so the library can show which clips
/// are uploaded. Clips outside the library folder are left alone.
pub fn uploaded(path: &Path, upload: Upload) -> Result<(), BridgeError> {
    let path = clip_path(&path.to_string_lossy())?;
    let notes = sidecar::Notes {
        upload: Some(upload),
        ..sidecar::notes(&path)
    };
    sidecar::write_notes(&path, &notes)
        .map_err(|error| failed("Couldn't note the clip's link", error))
}

pub struct Source {
    pub name: String,
    pub game: Option<String>,
    pub thumbnail: Option<PathBuf>,
}

pub fn source(path: &Path) -> Source {
    Source {
        name: path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
        game: sidecar::notes(path).game.map(|game| game.name),
        thumbnail: sidecar::thumbnail(path),
    }
}

pub fn info(path: &Path) -> Result<Clip, BridgeError> {
    let metadata = fs::metadata(path).map_err(|error| failed("Couldn't read the clip", error))?;
    let probe = probe::read(path).map_err(|error| failed("Couldn't read the clip", error))?;
    let notes = sidecar::notes(path);
    let recorded_at = metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0.0, |since| since.as_millis() as f64);
    Ok(Clip {
        path: path.to_string_lossy().into_owned(),
        name: path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
        recorded_at,
        duration: probe.duration,
        width: probe.width,
        height: probe.height,
        size: metadata.len() as f64,
        thumbnail: sidecar::thumbnail(path)
            .map(|thumbnail| thumbnail.to_string_lossy().into_owned()),
        edit: notes.edit,
        game: notes.game.as_ref().map(games::info),
        audio_tracks: probe.audio,
        recording: notes.recording,
        upload: notes.upload,
    })
}

fn clip_path(path: &str) -> Result<PathBuf, BridgeError> {
    let path = PathBuf::from(path);
    if path.parent() != Some(folder()?.as_path())
        || path
            .extension()
            .is_none_or(|extension| extension != EXTENSION)
    {
        return Err(BridgeError::new("That isn't one of your clips"));
    }
    Ok(path)
}

fn failed(what: &str, error: std::io::Error) -> BridgeError {
    BridgeError::new(format!("{what}: {error}"))
}

/// Forgets a share that was deleted, so its clip stops showing as uploaded.
pub fn forget_upload(id: &str) {
    let Ok(entries) = folder().and_then(|folder| {
        fs::read_dir(folder).map_err(|error| failed("Couldn't read the clips folder", error))
    }) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path
            .extension()
            .is_none_or(|extension| extension != EXTENSION)
        {
            continue;
        }
        let notes = sidecar::notes(&path);
        if notes.upload.as_ref().is_some_and(|upload| upload.id == id) {
            let notes = sidecar::Notes {
                upload: None,
                ..notes
            };
            if let Err(error) = sidecar::write_notes(&path, &notes) {
                eprintln!("Couldn't forget the clip's link: {error}");
            }
        }
    }
}
