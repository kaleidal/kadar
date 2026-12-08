use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use super::{Edit, Upload};
use crate::games::Game;

const FOLDER: &str = ".kadar";
const EXTENSIONS: [&str; 7] = [
    "jpg",
    "json",
    "strip.jpg",
    "strip.json",
    "scrub.jpg",
    "scrub.json",
    "peaks",
];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Notes {
    pub edit: Option<Edit>,
    pub game: Option<Game>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub recording: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<f64>,
    pub upload: Option<Upload>,
}

pub fn thumbnail(clip: &Path) -> Option<PathBuf> {
    Some(path(clip, "jpg")).filter(|path| path.exists())
}

pub fn notes(clip: &Path) -> Notes {
    fs::read(path(clip, "json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn write_notes(clip: &Path, notes: &Notes) -> io::Result<()> {
    let path = path(clip, "json");
    if notes.edit.is_none()
        && notes.game.is_none()
        && !notes.recording
        && notes.marks.is_empty()
        && notes.upload.is_none()
    {
        return remove(&path);
    }
    fs::create_dir_all(path.parent().expect("sidecars live in a folder"))?;
    fs::write(path, serde_json::to_vec(notes).expect("notes serialize"))
}

pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    for extension in EXTENSIONS {
        let source = path(from, extension);
        if source.exists() {
            fs::rename(source, path(to, extension))?;
        }
    }
    Ok(())
}

pub fn delete(clip: &Path) -> io::Result<()> {
    EXTENSIONS
        .iter()
        .try_for_each(|extension| remove(&path(clip, extension)))
}

pub fn path(clip: &Path, extension: &str) -> PathBuf {
    let stem = clip
        .file_stem()
        .expect("clips have a name")
        .to_string_lossy();
    clip.with_file_name(FOLDER)
        .join(format!("{stem}.{extension}"))
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
