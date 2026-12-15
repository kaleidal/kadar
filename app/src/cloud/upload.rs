use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

use sabine::prelude::*;
use ureq::SendBody;

use super::{
    api::{self, AGENT, Failure},
    types::{Part, Upload},
};

const WORKERS: usize = 4;
const ATTEMPTS: u32 = 5;
const BACKOFF: Duration = Duration::from_millis(500);

pub struct Progress<'a> {
    total: u64,
    sent: AtomicU64,
    permille: AtomicU32,
    report: &'a (dyn Fn(u64) + Sync),
}

impl<'a> Progress<'a> {
    pub fn new(total: u64, report: &'a (dyn Fn(u64) + Sync)) -> Self {
        Self {
            total,
            sent: AtomicU64::new(0),
            permille: AtomicU32::new(0),
            report,
        }
    }

    fn take_back(&self, bytes: u64) {
        self.sent.fetch_sub(bytes, Ordering::Relaxed);
    }

    fn add(&self, bytes: u64) {
        let sent = self.sent.fetch_add(bytes, Ordering::Relaxed) + bytes;
        let permille = (sent * 1000 / self.total.max(1)) as u32;
        if self.permille.fetch_max(permille, Ordering::Relaxed) < permille {
            (self.report)(sent);
        }
    }
}

struct Counted<'a, R> {
    inner: R,
    progress: &'a Progress<'a>,
    counted: u64,
}

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(buffer)?;
        self.counted += read as u64;
        self.progress.add(read as u64);
        Ok(read)
    }
}

fn unreadable(error: io::Error) -> CommandError {
    CommandError::new(format!("Couldn't read the clip: {error}"))
}

fn part(
    path: &Path,
    upload: &Upload,
    index: usize,
    progress: &Progress,
) -> Result<Part, CommandError> {
    let mut attempt = 1;
    loop {
        match put(path, upload, index, progress)? {
            Ok(etag) => {
                return Ok(Part {
                    part_number: index + 1,
                    etag,
                });
            }
            Err(failure) if attempt < ATTEMPTS && retryable(&failure) => {
                thread::sleep(BACKOFF * 2u32.pow(attempt - 1));
                attempt += 1;
            }
            Err(failure) => return Err(failure.into()),
        }
    }
}

fn retryable(failure: &Failure) -> bool {
    failure.status == 0 || failure.status >= 500
}

/// Sends one part, giving back what it counted toward the progress if it fails.
fn put(
    path: &Path,
    upload: &Upload,
    index: usize,
    progress: &Progress,
) -> Result<Result<String, Failure>, CommandError> {
    let offset = index as u64 * upload.part_size;
    let length = upload.part_size.min(progress.total - offset);
    let mut file = File::open(path).map_err(unreadable)?;
    file.seek(SeekFrom::Start(offset)).map_err(unreadable)?;
    let mut body = Counted {
        inner: file.take(length),
        progress,
        counted: 0,
    };
    let sent = api::check(
        AGENT
            .put(&upload.parts[index])
            .header("content-length", length)
            .send(SendBody::from_reader(&mut body)),
    )
    .and_then(|response| {
        response
            .headers()
            .get("etag")
            .and_then(|etag| etag.to_str().ok())
            .map(str::to_owned)
            .ok_or_else(|| Failure {
                status: 0,
                message: "The upload wasn't acknowledged".into(),
            })
    });
    if sent.is_err() {
        progress.take_back(body.counted);
    }
    Ok(sent)
}

pub fn send(path: &Path, upload: &Upload, progress: &Progress) -> Result<Vec<Part>, CommandError> {
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let parts = Mutex::new(Vec::with_capacity(upload.parts.len()));
    let error = Mutex::new(None);
    thread::scope(|scope| {
        for _ in 0..WORKERS.min(upload.parts.len()) {
            scope.spawn(|| {
                while !failed.load(Ordering::Relaxed) {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    if index >= upload.parts.len() {
                        return;
                    }
                    match part(path, upload, index, progress) {
                        Ok(part) => parts.lock().expect("parts lock").push(part),
                        Err(problem) => {
                            failed.store(true, Ordering::Relaxed);
                            *error.lock().expect("error lock") = Some(problem);
                        }
                    }
                }
            });
        }
    });
    if let Some(problem) = error.into_inner().expect("error lock") {
        return Err(problem);
    }
    let mut parts = parts.into_inner().expect("parts lock");
    parts.sort_by_key(|part| part.part_number);
    Ok(parts)
}
