//! Clips kept in the cloud, listed next to the ones on this PC.

use std::{
    fs::{self, File},
    path::PathBuf,
    time::{Duration, UNIX_EPOCH},
};

use sabine::prelude::*;

use super::{Clip, Upload, failed, folder, info, sidecar, unique};
use crate::games::{self, Game};

pub struct Remote {
    pub upload: Upload,
    pub video: String,
    pub thumbnail: Option<PathBuf>,
    pub title: String,
    pub game: Option<Game>,
    pub recorded_at: f64,
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub size: f64,
}

impl Remote {
    pub fn clip(&self) -> Clip {
        Clip {
            path: self.video.clone(),
            name: self.title.clone(),
            recorded_at: self.recorded_at,
            duration: self.duration,
            width: self.width,
            height: self.height,
            size: self.size,
            thumbnail: self
                .thumbnail
                .as_ref()
                .map(|thumbnail| thumbnail.to_string_lossy().into_owned()),
            edit: None,
            game: self.game.as_ref().map(games::info),
            audio_tracks: Vec::new(),
            recording: false,
            marks: Vec::new(),
            upload: Some(self.upload.clone()),
            cloud: true,
        }
    }
}

/// Saves a cloud clip into the library as if it had been recorded here, with
/// `download` writing the video.
pub fn keep(
    remote: &Remote,
    download: impl FnOnce(&mut File) -> Result<(), CommandError>,
) -> Result<Clip, CommandError> {
    let path = unique(&folder()?, &file_name(&remote.title));
    let partial = path.with_extension("part");
    let saved = File::create(&partial)
        .map_err(|error| failed("Couldn't save the clip", error))
        .and_then(|mut file| {
            download(&mut file)?;
            file.set_modified(UNIX_EPOCH + Duration::from_millis(remote.recorded_at as u64))
                .map_err(|error| failed("Couldn't save the clip", error))
        })
        .and_then(|()| {
            fs::rename(&partial, &path).map_err(|error| failed("Couldn't save the clip", error))
        });
    if let Err(error) = saved {
        let _ = fs::remove_file(&partial);
        return Err(error);
    }
    let notes = sidecar::Notes {
        game: remote.game.clone(),
        upload: Some(remote.upload.clone()),
        ..Default::default()
    };
    sidecar::write_notes(&path, &notes)
        .map_err(|error| failed("Couldn't note the clip's link", error))?;
    if let Some(thumbnail) = &remote.thumbnail {
        let kept = sidecar::path(&path, "jpg");
        if let Err(error) = fs::copy(thumbnail, kept) {
            eprintln!("Couldn't keep the clip's thumbnail: {error}");
        }
    }
    info(&path)
}

fn file_name(title: &str) -> String {
    let name: String = title
        .chars()
        .map(|character| match character {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            character if character.is_control() => '-',
            character => character,
        })
        .collect();
    let name = name.trim().trim_start_matches('.');
    if name.is_empty() {
        "Kadar clip".into()
    } else {
        name.into()
    }
}
