//! Reads Medal's library: one SQLite database per account, with each clip's
//! details packed into a binary blob.

use std::{fs, path::PathBuf};

use rusqlite::{Connection, OpenFlags};
use sabine::prelude::*;

const CLIPS: &str = "SELECT local_content_id, created_at, video_path, thumbnail_path, metadata \
     FROM contents WHERE local_content_id NOT IN (SELECT local_content_id FROM deleted_contents)";

const STRING: u8 = 7;
const NUMBERS: [u8; 2] = [3, 5];

pub(super) struct Row {
    pub(super) id: String,
    pub(super) created: i64,
    pub(super) video: Option<String>,
    pub(super) thumbnail: Option<String>,
    pub(super) metadata: Vec<u8>,
}

pub(super) fn read() -> Result<Vec<Row>, CommandError> {
    let database =
        database().ok_or_else(|| CommandError::new("Medal isn't set up on this computer"))?;
    let connection = Connection::open_with_flags(&database, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| CommandError::new(format!("Couldn't open Medal's library: {error}")))?;
    let mut statement = connection
        .prepare(CLIPS)
        .map_err(|error| CommandError::new(format!("Couldn't read Medal's library: {error}")))?;
    let rows = statement
        .query_map([], |row| {
            Ok(Row {
                id: row.get(0)?,
                created: row.get(1)?,
                video: row.get(2)?,
                thumbnail: row.get(3)?,
                metadata: row.get(4)?,
            })
        })
        .and_then(Iterator::collect::<Result<Vec<_>, _>>)
        .map_err(|error| CommandError::new(format!("Couldn't read Medal's library: {error}")))?;
    Ok(rows)
}

/// Medal keeps one database per account; the newest one is the account in use.
fn database() -> Option<PathBuf> {
    let folder = dirs::config_dir()?.join("Medal");
    fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().is_some_and(|extension| extension == "db")
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("medal-"))
        })
        .max_by_key(|path| {
            fs::metadata(path)
                .and_then(|metadata| metadata.modified())
                .ok()
        })
}

/// Reads a string Medal stored under `key`.
pub(super) fn text(metadata: &[u8], key: &str) -> Option<String> {
    let (kind, value) = value(metadata, key)?;
    (kind == STRING)
        .then(|| String::from_utf8(value.to_vec()).ok())
        .flatten()
}

/// Reads a number Medal stored under `key`, which it keeps as text.
pub(super) fn number(metadata: &[u8], key: &str) -> Option<f64> {
    let (kind, value) = value(metadata, key)?;
    NUMBERS
        .contains(&kind)
        .then(|| std::str::from_utf8(value).ok()?.parse().ok())
        .flatten()
}

/// The value stored under `key`, with its kind. Keys and values each start
/// with a header byte holding the kind in its low nibble and the length in
/// its high one, where a length of 12 means the length follows in a byte and
/// 13 in two little-endian bytes.
fn value<'a>(metadata: &'a [u8], key: &str) -> Option<(u8, &'a [u8])> {
    let mut needle = header(STRING, key.len())?;
    needle.extend_from_slice(key.as_bytes());
    let start = metadata
        .windows(needle.len())
        .position(|window| window == needle.as_slice())?
        + needle.len();
    let header = *metadata.get(start)?;
    let (length, from) = match header >> 4 {
        short @ 0..12 => (usize::from(short), start + 1),
        12 => (usize::from(*metadata.get(start + 1)?), start + 2),
        13 => (
            usize::from(u16::from_le_bytes([
                *metadata.get(start + 1)?,
                *metadata.get(start + 2)?,
            ])),
            start + 3,
        ),
        _ => return None,
    };
    Some((header & 0x0f, metadata.get(from..from + length)?))
}

fn header(kind: u8, length: usize) -> Option<Vec<u8>> {
    let length = u8::try_from(length).ok()?;
    Some(if length < 12 {
        vec![length << 4 | kind]
    } else {
        vec![0xc0 | kind, length]
    })
}

#[cfg(test)]
mod tests {
    use super::{number, text};

    #[test]
    fn reads_short_and_long_strings() {
        let mut blob = b"\x57title\xc7\x11pirate shop token\xb7captionName\xa7Fortnite  ".to_vec();
        assert_eq!(text(&blob, "title").as_deref(), Some("pirate shop token"));
        assert_eq!(text(&blob, "captionName").as_deref(), Some("Fortnite  "));
        blob = b"\x57title\x07\xc7\x0cclipDuration".to_vec();
        assert_eq!(text(&blob, "title").as_deref(), Some(""));
        blob = b"\xc7\x0ccategoryName\x47REPO".to_vec();
        assert_eq!(text(&blob, "categoryName").as_deref(), Some("REPO"));
    }

    #[test]
    fn reads_numbers() {
        let blob =
            b"\xc7\x12videoLengthSeconds\x7560.2333\xc7\x0curlsExpireAt\xc3\x0d1796664600000"
                .to_vec();
        assert_eq!(number(&blob, "videoLengthSeconds"), Some(60.2333));
        assert_eq!(number(&blob, "urlsExpireAt"), Some(1796664600000.0));
    }
}
