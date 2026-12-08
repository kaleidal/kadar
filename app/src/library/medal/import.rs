use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, SystemTime},
};

use sabine::{BridgeEventEmitter, prelude::*};

use super::{
    Cancel, FINISHED, Imported, MedalFinished, MedalPlan, MedalProgress, PROGRESS, Request,
    database::{Row, number, read, text},
    online::{Download, download, online_link, share_page},
};
use crate::{
    games::{self, Game},
    library::{EXTENSION, failed, folder, sidecar},
    settings,
};

pub(super) const PARTIAL: &str = "part";
const RESERVED: &str = r#"<>:"/\|?*"#;

/// Where a clip comes from.
enum Origin {
    File(PathBuf),
    Online,
}

/// Where imported clips go, and the installed games their game names are matched to.
pub(super) struct Destination {
    pub(super) folder: PathBuf,
    games: Vec<Game>,
}

static EVENTS: OnceLock<BridgeEventEmitter> = OnceLock::new();
pub(super) static CANCEL: AtomicBool = AtomicBool::new(false);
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
                progress: latest().clone(),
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
    *latest() = None;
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

fn latest() -> std::sync::MutexGuard<'static, Option<MedalProgress>> {
    LATEST.lock().expect("Medal progress lock")
}

fn run() -> Result<Imported, BridgeError> {
    let rows = read()?;
    let destination = Destination {
        folder: folder()?,
        games: games::installed(),
    };
    fs::create_dir_all(&destination.folder)
        .map_err(|error| failed("Couldn't make the clips folder", error))?;
    remove_interrupted_downloads(&destination.folder);
    let mut done = remembered();
    let mut result = Imported::default();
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
        if CANCEL.load(Ordering::Relaxed) {
            result.cancelled = true;
            break;
        }
        let progress = Progress {
            done: count as u32,
            total,
            name: name(&row),
        };
        progress.tell(0.0);
        match origin {
            Origin::File(video) => match copy(&row, &video, &destination) {
                Ok(()) => result.imported += 1,
                Err(error) => {
                    eprintln!("Couldn't copy a Medal clip: {}", error.message);
                    result.failed += 1;
                    continue;
                }
            },
            Origin::Online => match download(&row, &destination, &progress) {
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

fn remove_interrupted_downloads(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path
            .extension()
            .is_some_and(|extension| extension == PARTIAL)
        {
            let _ = fs::remove_file(path);
        }
    }
}

pub(super) struct Progress {
    done: u32,
    total: u32,
    name: String,
}

impl Progress {
    pub(super) fn tell(&self, part: f64) {
        let progress = MedalProgress {
            done: self.done,
            total: self.total,
            name: self.name.clone(),
            part,
        };
        if let Some(events) = EVENTS.get() {
            events.send(&PROGRESS, &progress);
        }
        *latest() = Some(progress);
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

fn copy(row: &Row, video: &Path, destination: &Destination) -> Result<(), BridgeError> {
    let to = unique(&destination.folder, &name(row));
    fs::copy(video, &to).map_err(|error| failed("Couldn't copy a Medal clip", error))?;
    if let Some(thumbnail) = row
        .thumbnail
        .as_deref()
        .map(Path::new)
        .filter(|path| path.is_file())
    {
        let _ = fs::copy(thumbnail, thumbnail_path(&to));
    }
    settle(row, &to, game_folder(video), destination)
}

pub(super) fn name(row: &Row) -> String {
    ["title", "contentTitle"]
        .into_iter()
        .filter_map(|key| text(&row.metadata, key))
        .map(|title| clean(&title))
        .find(|title| !title.is_empty() && title != "Untitled")
        .unwrap_or_else(|| dated(row.created))
}

pub(super) fn thumbnail_path(clip: &Path) -> PathBuf {
    let path = sidecar::path(clip, "jpg");
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    path
}

/// Dates the clip to when Medal made it and notes its game.
pub(super) fn settle(
    row: &Row,
    clip: &Path,
    folder_game: Option<String>,
    destination: &Destination,
) -> Result<(), BridgeError> {
    let created = SystemTime::UNIX_EPOCH + Duration::from_secs(row.created.max(0) as u64);
    fs::File::options()
        .write(true)
        .open(clip)
        .and_then(|file| file.set_modified(created))
        .map_err(|error| failed("Couldn't date a Medal clip", error))?;
    let game = ["captionName", "categoryName"]
        .into_iter()
        .filter_map(|key| text(&row.metadata, key))
        .map(|name| name.trim().to_string())
        .find(|name| !name.is_empty())
        .or(folder_game)
        .map(|name| games::named(&destination.games, &name));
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
        .filter(|&character| {
            !character.is_control() && !breaks_file_urls(character) && !RESERVED.contains(character)
        })
        .collect::<String>()
        .trim_matches(|character: char| character == '.' || character.is_whitespace())
        .to_string()
}

fn breaks_file_urls(character: char) -> bool {
    matches!(character, '\u{fe0e}' | '\u{fe0f}')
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

pub(super) fn unique(folder: &Path, name: &str) -> PathBuf {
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
