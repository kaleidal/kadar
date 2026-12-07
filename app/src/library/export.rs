use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, LazyLock, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use kadar_export::{Edit, Job, Outcome, Segment, Track};
use sabine::{BridgeEvent, BridgeEventEmitter, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{EXTENSION, Span, clip_path, failed, folder};

pub const PROGRESS: BridgeEvent<ExportProgress> = BridgeEvent::new("library.exportProgress");

pub(super) const FOLDER: &str = "Exports";

#[derive(Clone, Serialize, Type)]
pub struct ExportProgress {
    path: String,
    progress: f64,
}

#[derive(Deserialize, Type)]
pub struct Export {
    path: String,
    segments: Vec<Span>,
    tracks: Vec<TrackMix>,
    quality: ExportQuality,
    /// Made only to upload: written to a scratch folder instead of the exports
    /// one, and deleted once it's sent.
    #[serde(default)]
    upload: bool,
}

#[derive(Deserialize, Type)]
pub struct TrackMix {
    index: u32,
    volume: f64,
}

#[derive(Clone, Copy, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ExportQuality {
    High,
    Balanced,
    Small,
}

#[derive(Serialize, Type)]
pub struct Exported {
    folder: String,
    path: String,
}

#[derive(Deserialize, Type)]
pub struct Cancel {
    path: String,
}

static EVENTS: OnceLock<BridgeEventEmitter> = OnceLock::new();
static RUNNING: LazyLock<Mutex<HashMap<PathBuf, Arc<AtomicBool>>>> = LazyLock::new(Mutex::default);

pub fn launch(events: BridgeEventEmitter) {
    let _ = EVENTS.set(events);
}

pub async fn export(request: Export) -> Result<Option<Exported>, BridgeError> {
    let source = clip_path(&request.path)?;
    let segments = segments(&request.segments)?;
    let folder = if request.upload {
        scratch()
    } else {
        folder()?.join(FOLDER)
    };
    fs::create_dir_all(&folder)
        .map_err(|error| failed("Couldn't make the exports folder", error))?;
    let cancel = Arc::new(AtomicBool::new(false));
    if running().insert(source.clone(), cancel.clone()).is_some() {
        return Err(BridgeError::new("This clip is already exporting"));
    }
    let destination = destination(&folder, &source);
    let job = Job {
        destination: destination.clone(),
        source: source.clone(),
        edit: Edit { segments },
        tracks: request
            .tracks
            .iter()
            .map(|track| Track {
                index: track.index as usize,
                volume: track.volume,
            })
            .collect(),
        quality: match request.quality {
            ExportQuality::High => kadar_export::Quality::High,
            ExportQuality::Balanced => kadar_export::Quality::Balanced,
            ExportQuality::Small => kadar_export::Quality::Small,
        },
    };
    let (done, finished) = tokio::sync::oneshot::channel();
    let path = request.path;
    std::thread::Builder::new()
        .name("kadar-export".into())
        .spawn(move || {
            let events = EVENTS.get().expect("exports start with the app");
            let outcome = kadar_export::export(&job, &cancel, |progress| {
                events.send(
                    &PROGRESS,
                    &ExportProgress {
                        path: path.clone(),
                        progress,
                    },
                );
            });
            let _ = done.send(outcome);
        })
        .map_err(|error| failed("Couldn't start the export", error))?;
    let outcome = finished.await;
    running().remove(&source);
    match outcome.map_err(|_| BridgeError::new("The export stopped unexpectedly"))? {
        Ok(Outcome::Finished) => Ok(Some(Exported {
            folder: folder.to_string_lossy().into_owned(),
            path: destination.to_string_lossy().into_owned(),
        })),
        Ok(Outcome::Cancelled) => Ok(None),
        Err(error) => Err(BridgeError::new(format!(
            "Couldn't export the clip: {error:#}"
        ))),
    }
}

/// Where exports made only to upload wait to be sent.
pub fn scratch() -> PathBuf {
    std::env::temp_dir().join("Kadar uploads")
}

pub fn cancel(request: Cancel) -> Result<(), BridgeError> {
    if let Some(cancel) = running().get(&clip_path(&request.path)?) {
        cancel.store(true, Ordering::Relaxed);
    }
    Ok(())
}

fn running() -> MutexGuard<'static, HashMap<PathBuf, Arc<AtomicBool>>> {
    RUNNING.lock().expect("exports lock")
}

fn segments(spans: &[Span]) -> Result<Vec<Segment>, BridgeError> {
    let unusable = || BridgeError::new("That edit can't be exported");
    let mut next = Duration::ZERO;
    let segments = spans
        .iter()
        .map(|span| {
            let (Ok(start), Ok(end)) = (
                Duration::try_from_secs_f64(span.start),
                Duration::try_from_secs_f64(span.end),
            ) else {
                return Err(unusable());
            };
            let at = match span.at {
                Some(at) => Duration::try_from_secs_f64(at).map_err(|_| unusable())?,
                None => next,
            };
            if end <= start || at < next {
                return Err(unusable());
            }
            next = at + (end - start);
            Ok(Segment {
                source: start..end,
                at,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let ordered = segments
        .windows(2)
        .all(|pair| pair[0].source.end <= pair[1].source.start);
    if segments.is_empty() || !ordered {
        return Err(unusable());
    }
    Ok(segments)
}

fn destination(folder: &Path, source: &Path) -> PathBuf {
    let stem = source
        .file_stem()
        .expect("clips have a name")
        .to_string_lossy();
    (1..)
        .map(|attempt| match attempt {
            1 => folder.join(format!("{stem}.{EXTENSION}")),
            _ => folder.join(format!("{stem} {attempt}.{EXTENSION}")),
        })
        .find(|path| !path.exists())
        .expect("some name is free")
}
