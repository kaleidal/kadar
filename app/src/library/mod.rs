pub mod export;
mod probe;
mod sidecar;
mod storage;

pub use probe::read as measure;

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
pub struct Trim {
    start: f64,
    end: f64,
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
    trim: Option<Trim>,
    game: Option<GameInfo>,
    audio_tracks: Vec<String>,
    recording: bool,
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
pub struct SetTrim {
    path: String,
    trim: Option<Trim>,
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

pub fn set_trim(request: SetTrim) -> Result<(), BridgeError> {
    let path = clip_path(&request.path)?;
    let notes = sidecar::Notes {
        trim: request.trim,
        ..sidecar::notes(&path)
    };
    sidecar::write_notes(&path, &notes).map_err(|error| failed("Couldn't save the trim", error))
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
        trim: notes.trim,
        game: notes.game.as_ref().map(games::info),
        audio_tracks: probe.audio,
        recording: notes.recording,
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
