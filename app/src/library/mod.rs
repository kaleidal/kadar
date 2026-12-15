pub mod export;
pub mod medal;
pub mod preview;
mod probe;
pub mod remote;
mod sidecar;
mod storage;

pub use probe::read as measure;

use std::{
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use sabine::{AppEvent, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;

use self::probe::AudioTrack;
use crate::{
    games::{self, Game, GameInfo},
    settings,
};

const EXTENSION: &str = "mp4";

pub const PRUNED: AppEvent<Vec<String>> = AppEvent::new("library.pruned");

#[derive(Clone, Copy, Serialize, Deserialize, Type)]
pub struct Span {
    start: f64,
    end: f64,
    /// Where the span starts in the edited clip.
    at: f64,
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
    marks: Vec<f64>,
    upload: Option<Upload>,
    /// Kept in the cloud but not on this PC; its path is the video's address.
    cloud: bool,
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

pub fn folder() -> Result<PathBuf, CommandError> {
    if let Some(chosen) = settings::current().clips_folder {
        return Ok(chosen.into());
    }
    Ok(dirs::video_dir()
        .ok_or_else(|| CommandError::new("There's no Videos folder"))?
        .join("Kadar"))
}

pub fn list(_: List) -> Result<Library, CommandError> {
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

pub fn rename(request: Rename) -> Result<Clip, CommandError> {
    let from = clip_path(&request.path)?;
    let name = request.name.trim();
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
        return Err(CommandError::new("That name can't be used for a file"));
    }
    let to = from.with_file_name(format!("{name}.{EXTENSION}"));
    if to == from {
        return info(&from);
    }
    if to.exists() {
        return Err(CommandError::new("Another clip already has that name"));
    }
    fs::rename(&from, &to).map_err(|error| failed("Couldn't rename the clip", error))?;
    sidecar::rename(&from, &to)
        .map_err(|error| failed("Couldn't rename the clip's thumbnail", error))?;
    info(&to)
}

pub fn remove(request: Remove) -> Result<(), CommandError> {
    let path = clip_path(&request.path)?;
    trash::delete(&path).map_err(|error| {
        CommandError::new(format!("Couldn't move the clip to the trash: {error}"))
    })?;
    sidecar::delete(&path).map_err(|error| failed("Couldn't remove the clip's thumbnail", error))
}

/// Deletes a clip for good once it's backed up somewhere it never expires.
pub fn offload(request: Remove) -> Result<(), CommandError> {
    let path = clip_path(&request.path)?;
    if !sidecar::notes(&path)
        .upload
        .is_some_and(|upload| upload.expires_at.is_none())
    {
        return Err(CommandError::new("That clip isn't backed up yet"));
    }
    fs::remove_file(&path).map_err(|error| failed("Couldn't offload the clip", error))?;
    sidecar::delete(&path).map_err(|error| failed("Couldn't remove the clip's thumbnail", error))
}

pub fn set_edit(request: SetEdit) -> Result<(), CommandError> {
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

pub async fn storage(_: List) -> Result<Storage, CommandError> {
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
    .map_err(|error| CommandError::new(format!("Couldn't measure the clips folder: {error}")))?
}

pub fn prune(limit_gigabytes: u32) -> Result<Vec<String>, CommandError> {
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

pub fn tag(path: &Path, game: Option<Game>, recording: bool) -> Result<(), CommandError> {
    let notes = sidecar::Notes {
        game,
        recording,
        ..sidecar::notes(path)
    };
    sidecar::write_notes(path, &notes)
        .map_err(|error| failed("Couldn't note the clip's game", error))
}

/// Keeps the moments marked during a recording that fall within this part of
/// it, as seconds into the clip. Marks are wall-clock milliseconds.
pub fn keep_marks(path: &Path, marks: &[f64]) -> Result<(), CommandError> {
    if marks.is_empty() {
        return Ok(());
    }
    let metadata = fs::metadata(path).map_err(|error| failed("Couldn't read the clip", error))?;
    let probe = probe::read(path).map_err(|error| failed("Couldn't read the clip", error))?;
    let ended = modified(&metadata);
    let started = ended - probe.duration * 1000.0;
    let notes = sidecar::Notes {
        marks: marks
            .iter()
            .filter(|mark| (started..=ended).contains(*mark))
            .map(|mark| (mark - started) / 1000.0)
            .collect(),
        ..sidecar::notes(path)
    };
    sidecar::write_notes(path, &notes)
        .map_err(|error| failed("Couldn't note the clip's marks", error))
}

/// Remembers the link a clip was shared at, so the library can show which clips
/// are uploaded. Clips outside the library folder are left alone.
pub fn uploaded(path: &Path, upload: Upload) -> Result<(), CommandError> {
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
    pub game: Option<Game>,
    pub recorded_at: f64,
    pub thumbnail: Option<PathBuf>,
}

pub fn source(path: &Path) -> Source {
    Source {
        name: path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
        game: sidecar::notes(path).game,
        recorded_at: fs::metadata(path).map_or(0.0, |metadata| modified(&metadata)),
        thumbnail: sidecar::thumbnail(path),
    }
}

pub fn info(path: &Path) -> Result<Clip, CommandError> {
    let metadata = fs::metadata(path).map_err(|error| failed("Couldn't read the clip", error))?;
    let probe = probe::read(path).map_err(|error| failed("Couldn't read the clip", error))?;
    let notes = sidecar::notes(path);
    let recorded_at = modified(&metadata);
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
        marks: notes.marks,
        upload: notes.upload,
        cloud: false,
    })
}

/// A path in `folder` for a clip called `name` that no other clip has.
fn unique(folder: &Path, name: &str) -> PathBuf {
    let mut path = folder.join(format!("{name}.{EXTENSION}"));
    let mut count = 2;
    while path.exists() {
        path = folder.join(format!("{name} ({count}).{EXTENSION}"));
        count += 1;
    }
    path
}

fn modified(metadata: &fs::Metadata) -> f64 {
    metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0.0, |since| since.as_millis() as f64)
}

fn clip_path(path: &str) -> Result<PathBuf, CommandError> {
    let path = PathBuf::from(path);
    if path.parent() != Some(folder()?.as_path())
        || path
            .extension()
            .is_none_or(|extension| extension != EXTENSION)
    {
        return Err(CommandError::new("That isn't one of your clips"));
    }
    Ok(path)
}

fn failed(what: &str, error: std::io::Error) -> CommandError {
    CommandError::new(format!("{what}: {error}"))
}

/// Forgets a share that was deleted, so its clip stops showing as uploaded.
pub fn forget_upload(id: &str) {
    let Some(entries) = folder().ok().and_then(|folder| fs::read_dir(folder).ok()) else {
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
