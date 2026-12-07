//! Moves an MP4's index (`moov`) in front of its media (`mdat`), so the file
//! starts playing before it has all arrived: in a browser, in Discord, on a
//! phone. Encoders write the index last, once they know where everything went.
//! Media Foundation can do this itself, but its version fails or garbles the
//! file, so it's done here: the index moves up and every place it points into
//! the media moves along with it.

use std::{
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
};

use anyhow::{Context, Result, bail};

/// Boxes that only hold other boxes, on the way down to the chunk offsets.
const CONTAINERS: [&[u8; 4]; 5] = [b"moov", b"trak", b"mdia", b"minf", b"stbl"];

struct Boxed {
    kind: [u8; 4],
    start: u64,
    size: u64,
}

pub fn faststart(path: &Path) -> Result<()> {
    let mut file = File::open(path)?;
    let boxes = top_level(&mut file)?;
    let (Some(moov), Some(mdat)) = (
        boxes.iter().find(|boxed| &boxed.kind == b"moov"),
        boxes.iter().find(|boxed| &boxed.kind == b"mdat"),
    ) else {
        bail!("the file has no index or no media");
    };
    if moov.start < mdat.start {
        return Ok(());
    }

    let mut index = vec![0; usize::try_from(moov.size)?];
    file.seek(SeekFrom::Start(moov.start))?;
    file.read_exact(&mut index)?;
    if !shift(&mut index[8..], moov.size)? {
        // An offset past what the index can hold: playable as it is, so it stays.
        return Ok(());
    }

    let moved = path.with_extension("faststart");
    let written = (|| -> Result<()> {
        let mut out = BufWriter::new(File::create(&moved)?);
        let mut from = BufReader::new(&mut file);
        for boxed in &boxes {
            if &boxed.kind == b"moov" {
                continue;
            }
            if boxed.start == mdat.start {
                out.write_all(&index)?;
            }
            from.seek(SeekFrom::Start(boxed.start))?;
            let copied = io::copy(&mut (&mut from).take(boxed.size), &mut out)?;
            if copied != boxed.size {
                bail!("the file ended early");
            }
        }
        out.flush()?;
        Ok(())
    })();
    drop(file);
    if let Err(error) = written {
        let _ = fs::remove_file(&moved);
        return Err(error);
    }
    fs::rename(&moved, path).context("couldn't replace the file")
}

fn top_level(file: &mut File) -> Result<Vec<Boxed>> {
    let length = file.metadata()?.len();
    let mut boxes = Vec::new();
    let mut start = 0;
    while start + 8 <= length {
        file.seek(SeekFrom::Start(start))?;
        let mut header = [0; 16];
        file.read_exact(&mut header[..8])?;
        let mut size = u64::from(u32::from_be_bytes(header[..4].try_into()?));
        if size == 1 {
            file.read_exact(&mut header[8..])?;
            size = u64::from_be_bytes(header[8..].try_into()?);
        } else if size == 0 {
            size = length - start;
        }
        if size < 8 || start + size > length {
            bail!("the file's boxes don't add up");
        }
        boxes.push(Boxed {
            kind: header[4..8].try_into()?,
            start,
            size,
        });
        start += size;
    }
    Ok(boxes)
}

/// Adds `by` to every chunk offset under these boxes, and says whether they all
/// still fit.
fn shift(mut boxes: &mut [u8], by: u64) -> Result<bool> {
    while boxes.len() >= 8 {
        let size = u32::from_be_bytes(boxes[..4].try_into()?) as usize;
        if size < 8 || size > boxes.len() {
            bail!("the index's boxes don't add up");
        }
        let (current, rest) = boxes.split_at_mut(size);
        let kind: [u8; 4] = current[4..8].try_into()?;
        let body = &mut current[8..];
        if CONTAINERS.contains(&&kind) {
            if !shift(body, by)? {
                return Ok(false);
            }
        } else if &kind == b"stco" || &kind == b"co64" {
            let wide = &kind == b"co64";
            let width = if wide { 8 } else { 4 };
            let count =
                u32::from_be_bytes(body.get(4..8).context("a short offset table")?.try_into()?)
                    as usize;
            let table = body
                .get_mut(8..8 + count * width)
                .context("a short offset table")?;
            for entry in table.chunks_exact_mut(width) {
                if wide {
                    let offset = u64::from_be_bytes(entry.try_into()?) + by;
                    entry.copy_from_slice(&offset.to_be_bytes());
                } else {
                    let Ok(offset) =
                        u32::try_from(u64::from(u32::from_be_bytes(entry.try_into()?)) + by)
                    else {
                        return Ok(false);
                    };
                    entry.copy_from_slice(&offset.to_be_bytes());
                }
            }
        }
        boxes = rest;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        out
    }

    #[test]
    fn moves_the_index_first_and_its_offsets_along() {
        let ftyp = boxed(b"ftyp", b"isom\0\0\0\0");
        let mdat = boxed(b"mdat", b"FRAMEONEFRAMETWO");
        let first = (ftyp.len() + 8) as u32;
        let mut stco = vec![0, 0, 0, 0, 0, 0, 0, 2];
        stco.extend_from_slice(&first.to_be_bytes());
        stco.extend_from_slice(&(first + 8).to_be_bytes());
        let stbl = boxed(b"stbl", &boxed(b"stco", &stco));
        let moov = boxed(
            b"moov",
            &boxed(b"trak", &boxed(b"mdia", &boxed(b"minf", &stbl))),
        );
        let path = std::env::temp_dir().join(format!("kadar-faststart-{}.mp4", std::process::id()));
        fs::write(&path, [ftyp.clone(), mdat.clone(), moov.clone()].concat()).unwrap();

        faststart(&path).unwrap();
        let out = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();

        assert_eq!(out.len(), ftyp.len() + moov.len() + mdat.len());
        assert_eq!(&out[ftyp.len() + 4..ftyp.len() + 8], b"moov");
        let after = ftyp.len() + moov.len();
        assert_eq!(&out[after + 4..after + 8], b"mdat");
        // The two offsets close the index; each should still find its frame.
        let read = |at: usize| u32::from_be_bytes(out[at..at + 4].try_into().unwrap()) as usize;
        let (one, two) = (read(after - 8), read(after - 4));
        assert_eq!(&out[one..one + 8], b"FRAMEONE");
        assert_eq!(&out[two..two + 8], b"FRAMETWO");
    }
}
