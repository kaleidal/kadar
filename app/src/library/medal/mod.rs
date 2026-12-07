//! Brings clips over from Medal: the clips it keeps on this computer, the
//! edits exported from its editor, and the clips that only live on medal.tv.

mod database;
mod online;

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex, OnceLock, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, SystemTime},
};

use sabine::{BridgeEvent, BridgeEventEmitter, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;

use self::{
    database::{Row, number, read, text},
    online::{Download, download, online_link, share_page},
};
use super::{EXTENSION, folder, sidecar};
use crate::{games, settings};

pub const PROGRESS: BridgeEvent<MedalProgress> = BridgeEvent::new("library.medalProgress");

/// Sent once an import ends, with what it brought over or why it stopped.
pub const FINISHED: BridgeEvent<MedalFinished> = BridgeEvent::new("library.medalFinished");

#[derive(Deserialize, Type)]
pub struct Request {}

#[derive(Deserialize, Type)]
pub struct Cancel {}

/// What an import would do, read without changing anything.
#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MedalPlan {
    /// Clips Medal keeps on this computer, to be copied.
    copy: u32,
    /// Clips only on medal.tv, to be downloaded.
    download: u32,
    /// How long the clips to download run, in seconds.
    download_seconds: f64,
    /// Clips brought over by an earlier import.
    already: u32,
    /// Whether an import is under way, which the page loses track of when it reloads.
    running: bool,
    /// How far that import has got.
    progress: Option<MedalProgress>,
}

#[derive(Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    /// Clips copied from this computer this time.
    imported: u32,
    /// Clips downloaded from medal.tv this time.
    downloaded: u32,
    /// Clips brought over by an earlier import.
    already: u32,
    /// Clips medal.tv wouldn't hand over, such as ones since deleted there.
    refused: u32,
    /// Clips that couldn't be brought over, such as when medal.tv was unreachable.
    failed: u32,
    /// Whether the import was stopped before it got through every clip.
    cancelled: bool,
}

#[derive(Clone, Serialize, Type)]
pub struct MedalProgress {
    /// Clips finished so far.
    done: u32,
    total: u32,
    /// The clip being brought over.
    name: String,
    /// How much of that clip has arrived, from 0 to 1.
    part: f64,
}

#[derive(Clone, Serialize, Type)]
pub struct MedalFinished {
    /// What the import brought over, unless it failed.
    imported: Option<Imported>,
    /// Why it failed.
    error: Option<String>,
}

/// Where a clip comes from.
enum Origin {
    File(PathBuf),
    Online,
}

static EVENTS: OnceLock<BridgeEventEmitter> = OnceLock::new();
static CANCEL: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);
static LATEST: Mutex<Option<MedalProgress>> = Mutex::new(None);

/// Marks an import as under way until it's dropped, even when the import panics.
struct Running;

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::Release);
    }
}

pub fn launch(events: BridgeEventEmitter) {
    let _ = EVENTS.set(events);
}

pub async fn preflight(_: Request) -> Result<MedalPlan, BridgeError> {
    sabine::async_runtime()
        .spawn_blocking(|| {
            let done = remembered();
            let mut plan = MedalPlan {
                copy: 0,
                download: 0,
                download_seconds: 0.0,
                already: 0,
                running: RUNNING.load(Ordering::Acquire),
                progress: LATEST
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone(),
            };
            for row in read()? {
                match origin(&row) {
                    None => {}
                    Some(_) if done.contains(&row.id) => plan.already += 1,
                    Some(Origin::File(_)) => plan.copy += 1,
                    Some(Origin::Online) => {
                        plan.download += 1;
                        plan.download_seconds +=
                            number(&row.metadata, "videoLengthSeconds").unwrap_or(0.0);
                    }
                }
            }
            Ok(plan)
        })
        .await
        .map_err(|error| BridgeError::new(format!("Couldn't read Medal's library: {error}")))?
}

/// Starts an import and answers straight away. A whole import takes far longer
/// than a bridge call may wait, so how it goes arrives as [`PROGRESS`] and how
/// it ended as [`FINISHED`].
pub fn import(_: Request) -> Result<(), BridgeError> {
    if RUNNING.swap(true, Ordering::AcqRel) {
        return Err(BridgeError::new("Medal is already importing"));
    }
    let running = Running;
    CANCEL.store(false, Ordering::Relaxed);
    *LATEST.lock().unwrap_or_else(PoisonError::into_inner) = None;
    thread::Builder::new()
        .name("kadar-medal".into())
        .spawn(move || {
            let outcome = run();
            drop(running);
            let finished = match outcome {
                Ok(imported) => MedalFinished {
                    imported: Some(imported),
                    error: None,
                },
                Err(error) => MedalFinished {
                    imported: None,
                    error: Some(error.message),
                },
            };
            if let Some(events) = EVENTS.get() {
                events.send(&FINISHED, &finished);
            }
        })
        .map_err(|error| BridgeError::new(format!("Couldn't start the import: {error}")))?;
    Ok(())
}

pub fn cancel(_: Cancel) -> Result<(), BridgeError> {
    CANCEL.store(true, Ordering::Relaxed);
    Ok(())
}

fn run() -> Result<Imported, BridgeError> {
    let rows = read()?;
    let into = folder()?;
    fs::create_dir_all(&into).map_err(|error| failed("Couldn't make the clips folder", error))?;
    // A download cut off when Kadar quit leaves its part behind.
    for entry in fs::read_dir(&into).into_iter().flatten().flatten() {
        if entry
            .path()
            .extension()
            .is_some_and(|extension| extension == "part")
        {
            let _ = fs::remove_file(entry.path());
        }
    }
    let mut done = remembered();
    let mut result = Imported {
        imported: 0,
        downloaded: 0,
        already: 0,
        refused: 0,
        failed: 0,
        cancelled: false,
    };
    let mut wanted = Vec::new();
    for row in rows {
        let Some(origin) = origin(&row) else {
            continue;
        };
        if done.contains(&row.id) {
            result.already += 1;
        } else {
            wanted.push((row, origin));
        }
    }
    let total = wanted.len() as u32;
    for (count, (row, origin)) in wanted.into_iter().enumerate() {
        let progress = Progress {
            done: count as u32,
            total,
            name: name(&row),
        };
        progress.tell(0.0);
        if CANCEL.load(Ordering::Relaxed) {
            result.cancelled = true;
            break;
        }
        match origin {
            Origin::File(video) => {
                copy(&row, &video, &into)?;
                result.imported += 1;
            }
            Origin::Online => match download(&row, &into, &progress) {
                Ok(Download::Done) => result.downloaded += 1,
                Ok(Download::Refused) => {
                    result.refused += 1;
                    continue;
                }
                Ok(Download::Cancelled) => {
                    result.cancelled = true;
                    break;
                }
                Err(error) => {
                    eprintln!("Couldn't download a Medal clip: {}", error.message);
                    result.failed += 1;
                    continue;
                }
            },
        }
        done.insert(row.id);
        remember(&done);
    }
    if !result.cancelled {
        Progress {
            done: total,
            total,
            name: String::new(),
        }
        .tell(0.0);
    }
    Ok(result)
}

struct Progress {
    done: u32,
    total: u32,
    name: String,
}

impl Progress {
    fn tell(&self, part: f64) {
        let progress = MedalProgress {
            done: self.done,
            total: self.total,
            name: self.name.clone(),
            part,
        };
        if let Some(events) = EVENTS.get() {
            events.send(&PROGRESS, &progress);
        }
        *LATEST.lock().unwrap_or_else(PoisonError::into_inner) = Some(progress);
    }
}

/// A clip's file on this computer, or else whether it can be downloaded.
fn origin(row: &Row) -> Option<Origin> {
    if let Some(video) = row
        .video
        .as_deref()
        .map(PathBuf::from)
        .filter(|path| path.is_file())
    {
        return Some(Origin::File(video));
    }
    (online_link(row).is_some() || share_page(row).is_some()).then_some(Origin::Online)
}

fn copy(row: &Row, video: &Path, into: &Path) -> Result<(), BridgeError> {
    let to = unique(into, &name(row));
    fs::copy(video, &to).map_err(|error| failed("Couldn't copy a Medal clip", error))?;
    if let Some(thumbnail) = row
        .thumbnail
        .as_deref()
        .map(Path::new)
        .filter(|path| path.is_file())
    {
        let into = thumbnail_path(&to);
        let _ = fs::copy(thumbnail, into);
    }
    settle(row, &to, game_folder(video))
}

fn name(row: &Row) -> String {
    ["title", "contentTitle"]
        .into_iter()
        .filter_map(|key| text(&row.metadata, key))
        .map(|title| clean(&title))
        .find(|title| !title.is_empty() && title != "Untitled")
        .unwrap_or_else(|| dated(row.created))
}

fn thumbnail_path(clip: &Path) -> PathBuf {
    let path = sidecar::path(clip, "jpg");
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    path
}

/// Dates the clip to when Medal made it and notes its game.
fn settle(row: &Row, clip: &Path, folder_game: Option<String>) -> Result<(), BridgeError> {
    let created = SystemTime::UNIX_EPOCH + Duration::from_secs(row.created.max(0) as u64);
    if let Ok(file) = fs::File::options().write(true).open(clip) {
        let _ = file.set_modified(created);
    }
    let game = ["captionName", "categoryName"]
        .into_iter()
        .filter_map(|key| text(&row.metadata, key))
        .map(|name| name.trim().to_string())
        .find(|name| !name.is_empty())
        .or(folder_game)
        .map(|name| games::named(&name));
    if game.is_some() {
        let notes = sidecar::Notes {
            game,
            ..sidecar::notes(clip)
        };
        sidecar::write_notes(clip, &notes)
            .map_err(|error| failed("Couldn't note a Medal clip's game", error))?;
    }
    Ok(())
}

/// Medal files clips under a folder named after the game.
fn game_folder(video: &Path) -> Option<String> {
    let parent = video.parent()?;
    let grandparent = parent.parent()?.file_name()?.to_str()?;
    grandparent
        .eq_ignore_ascii_case("Clips")
        .then(|| parent.file_name()?.to_str().map(str::to_string))
        .flatten()
}

fn clean(title: &str) -> String {
    title
        .chars()
        .filter(|character| {
            !character.is_control()
                // Variation selectors break file URLs to the clip and its thumbnail.
                && !matches!(character, '\u{fe0e}' | '\u{fe0f}')
                && !r#"<>:"/\|?*"#.contains(*character)
        })
        .collect::<String>()
        .trim()
        .trim_end_matches('.')
        .trim_start_matches('.')
        .trim()
        .to_string()
}

fn dated(seconds: i64) -> String {
    jiff::Timestamp::from_second(seconds)
        .map(|time| {
            time.to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%Y-%m-%d %H-%M-%S")
                .to_string()
        })
        .unwrap_or_else(|_| "Medal clip".to_string())
}

fn unique(folder: &Path, name: &str) -> PathBuf {
    let mut path = folder.join(format!("{name}.{EXTENSION}"));
    let mut count = 2;
    while path.exists() {
        path = folder.join(format!("{name} ({count}).{EXTENSION}"));
        count += 1;
    }
    path
}

fn ledger() -> PathBuf {
    settings::data_folder().join("medal-imported.json")
}

fn remembered() -> BTreeSet<String> {
    fs::read(ledger())
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn remember(done: &BTreeSet<String>) {
    let _ = fs::create_dir_all(settings::data_folder());
    let _ = fs::write(ledger(), serde_json::to_vec(done).expect("ids serialize"));
}

fn failed(what: &str, error: std::io::Error) -> BridgeError {
    BridgeError::new(format!("{what}: {error}"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_drop_variation_selectors() {
        assert_eq!(
            super::clean("\u{2694}\u{fe0f} Elimination"),
            "\u{2694} Elimination"
        );
        assert_eq!(super::clean("a/b: c?"), "ab c");
    }
}
