//! Brings clips over from Medal: the clips it keeps on this computer, the
//! edits exported from its editor, and the clips that only live on medal.tv.

#[cfg(target_os = "windows")]
mod database;
#[cfg(target_os = "windows")]
mod import;
#[cfg(target_os = "windows")]
mod online;
#[cfg(not(target_os = "windows"))]
mod unsupported;

#[cfg(target_os = "windows")]
pub use import::{cancel, import, launch, preflight};
#[cfg(not(target_os = "windows"))]
pub use unsupported::{cancel, import, launch, preflight};

use sabine::BridgeEvent;
use serde::{Deserialize, Serialize};
use specta::Type;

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

#[derive(Clone, Default, Serialize, Type)]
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
