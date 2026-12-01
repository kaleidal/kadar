use std::{
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

use super::{EXTENSION, sidecar};

const GIGABYTE: u64 = 1_000_000_000;

struct Candidate {
    path: PathBuf,
    modified: SystemTime,
    size: u64,
}

pub fn prune(folder: &Path, limit_gigabytes: u32) -> io::Result<Vec<PathBuf>> {
    let limit = u64::from(limit_gigabytes) * GIGABYTE;
    let mut total = 0;
    let mut candidates = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let path = entry.path();
        if metadata.is_dir() {
            total += size(&path)?;
            continue;
        }
        total += metadata.len();
        if automatic(&path) {
            candidates.push(Candidate {
                path,
                modified: metadata.modified()?,
                size: metadata.len(),
            });
        }
    }
    candidates.sort_by_key(|candidate| candidate.modified);
    let mut removed = Vec::new();
    for candidate in candidates {
        if total <= limit {
            break;
        }
        trash::delete(&candidate.path).map_err(io::Error::other)?;
        sidecar::delete(&candidate.path)?;
        total = total.saturating_sub(candidate.size);
        removed.push(candidate.path);
    }
    Ok(removed)
}

fn automatic(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == EXTENSION)
        && path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(dated)
        && sidecar::notes(path).edit.is_none()
}

fn dated(stem: &str) -> bool {
    const PATTERN: &[u8] = b"0000-00-00 00-00-00";
    stem.len() == PATTERN.len()
        && stem
            .bytes()
            .zip(PATTERN)
            .all(|(byte, expected)| match expected {
                b'0' => byte.is_ascii_digit(),
                _ => byte == *expected,
            })
}

fn size(folder: &Path) -> io::Result<u64> {
    fs::read_dir(folder)?.try_fold(0, |total, entry| {
        let entry = entry?;
        let metadata = entry.metadata()?;
        Ok(total
            + if metadata.is_dir() {
                size(&entry.path())?
            } else {
                metadata.len()
            })
    })
}
