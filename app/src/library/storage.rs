use std::{
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

use super::{EXTENSION, export, sidecar};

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

/// How big the drive holding `path` is, and how much of it is free.
pub struct Drive {
    pub free: u64,
    pub total: u64,
}

#[cfg(target_os = "windows")]
pub fn drive(path: &Path) -> Option<Drive> {
    use windows::{Win32::Storage::FileSystem::GetDiskFreeSpaceExW, core::HSTRING};
    let (mut free, mut total) = (0, 0);
    unsafe {
        GetDiskFreeSpaceExW(
            &HSTRING::from(path.as_os_str()),
            Some(&raw mut free),
            Some(&raw mut total),
            None,
        )
    }
    .ok()?;
    Some(Drive { free, total })
}

#[cfg(not(target_os = "windows"))]
pub fn drive(path: &Path) -> Option<Drive> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    if unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return None;
    }
    let stats = unsafe { stats.assume_init() };
    let block = stats.f_frsize as u64;
    Some(Drive {
        free: stats.f_bavail as u64 * block,
        total: stats.f_blocks as u64 * block,
    })
}

/// Everything in `folder`, its subfolders included.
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

/// What the clips folder holds, in bytes.
#[derive(Default)]
pub struct Usage {
    /// Clips and anything else sitting in the folder itself.
    pub clips: u64,
    pub exports: u64,
    /// Thumbnails, edits and other folders.
    pub other: u64,
}

pub fn usage(folder: &Path) -> io::Result<Usage> {
    let mut usage = Usage::default();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        if !metadata.is_dir() {
            usage.clips += metadata.len();
        } else if entry.file_name() == export::FOLDER {
            usage.exports += size(&entry.path())?;
        } else {
            usage.other += size(&entry.path())?;
        }
    }
    Ok(usage)
}
