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
    header: u64,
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

    let mut original = vec![0; usize::try_from(moov.size)?];
    file.seek(SeekFrom::Start(moov.start))?;
    file.read_exact(&mut original)?;
    let index = moved(&original, usize::try_from(moov.header)?)?;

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
        let mut header_size = 8;
        if size == 1 {
            file.read_exact(&mut header[8..])?;
            size = u64::from_be_bytes(header[8..].try_into()?);
            header_size = 16;
        } else if size == 0 {
            size = length - start;
        }
        if size < 8 || start + size > length {
            bail!("the file's boxes don't add up");
        }
        boxes.push(Boxed {
            kind: header[4..8].try_into()?,
            start,
            header: header_size,
            size,
        });
        start += size;
    }
    Ok(boxes)
}

/// The index as it reads once it sits in front of the media: every chunk offset
/// moves along by the index's own size, in 64-bit tables if 32 bits no longer hold them.
fn moved(moov: &[u8], header: usize) -> Result<Vec<u8>> {
    let children = &moov[header..];
    let shifted = match rebuild(children, moov.len() as u64, false)? {
        Some(shifted) => shifted,
        None => {
            let widened = header + rebuild(children, 0, true)?.context("widened")?.len();
            rebuild(children, widened as u64, true)?.context("widened")?
        }
    };
    let mut out = Vec::with_capacity(header + shifted.len());
    if header == 16 {
        out.extend_from_slice(&1u32.to_be_bytes());
        out.extend_from_slice(b"moov");
        out.extend_from_slice(&((16 + shifted.len()) as u64).to_be_bytes());
    } else {
        out.extend_from_slice(&u32::try_from(8 + shifted.len())?.to_be_bytes());
        out.extend_from_slice(b"moov");
    }
    out.extend_from_slice(&shifted);
    Ok(out)
}

/// These boxes with `by` added to every chunk offset, or None when a 32-bit
/// table can't hold its offsets and `wide` doesn't allow 64-bit ones.
fn rebuild(mut boxes: &[u8], by: u64, wide: bool) -> Result<Option<Vec<u8>>> {
    let mut out = Vec::with_capacity(boxes.len());
    while boxes.len() >= 8 {
        let size = u32::from_be_bytes(boxes[..4].try_into()?) as usize;
        if size < 8 || size > boxes.len() {
            bail!("the index's boxes don't add up");
        }
        let (current, rest) = boxes.split_at(size);
        let kind: [u8; 4] = current[4..8].try_into()?;
        let body = &current[8..];
        if CONTAINERS.contains(&&kind) {
            let Some(inner) = rebuild(body, by, wide)? else {
                return Ok(None);
            };
            push(&mut out, &kind, &inner)?;
        } else if &kind == b"stco" || &kind == b"co64" {
            let Some(table) = offsets(body, &kind == b"co64", by, wide)? else {
                return Ok(None);
            };
            let kind = if table.wide { b"co64" } else { &kind };
            push(&mut out, kind, &table.body)?;
        } else {
            out.extend_from_slice(current);
        }
        boxes = rest;
    }
    Ok(Some(out))
}

struct Table {
    wide: bool,
    body: Vec<u8>,
}

fn offsets(body: &[u8], from_wide: bool, by: u64, wide: bool) -> Result<Option<Table>> {
    let width = if from_wide { 8 } else { 4 };
    let count =
        u32::from_be_bytes(body.get(4..8).context("a short offset table")?.try_into()?) as usize;
    let entries = body
        .get(8..8 + count * width)
        .context("a short offset table")?;
    let wide = from_wide || wide;
    let mut out = Vec::with_capacity(8 + count * if wide { 8 } else { 4 });
    out.extend_from_slice(&body[..8]);
    for entry in entries.chunks_exact(width) {
        let offset = by
            + if from_wide {
                u64::from_be_bytes(entry.try_into()?)
            } else {
                u64::from(u32::from_be_bytes(entry.try_into()?))
            };
        if wide {
            out.extend_from_slice(&offset.to_be_bytes());
        } else {
            let Ok(offset) = u32::try_from(offset) else {
                return Ok(None);
            };
            out.extend_from_slice(&offset.to_be_bytes());
        }
    }
    Ok(Some(Table { wide, body: out }))
}

fn push(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) -> Result<()> {
    out.extend_from_slice(&u32::try_from(body.len() + 8)?.to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    Ok(())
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
        let read = |at: usize| u32::from_be_bytes(out[at..at + 4].try_into().unwrap()) as usize;
        let (one, two) = (read(after - 8), read(after - 4));
        assert_eq!(&out[one..one + 8], b"FRAMEONE");
        assert_eq!(&out[two..two + 8], b"FRAMETWO");
    }

    #[test]
    fn widens_offsets_that_no_longer_fit_in_32_bits() {
        let near_the_end = u32::MAX - 4;
        let mut stco = vec![0, 0, 0, 0, 0, 0, 0, 1];
        stco.extend_from_slice(&near_the_end.to_be_bytes());
        let moov = boxed(b"moov", &boxed(b"trak", &boxed(b"stco", &stco)));

        let out = moved(&moov, 8).unwrap();

        assert_eq!(out.len(), moov.len() + 4);
        let table = out.len() - 24;
        assert_eq!(&out[table + 4..table + 8], b"co64");
        let offset = u64::from_be_bytes(out[out.len() - 8..].try_into().unwrap());
        assert_eq!(offset, u64::from(near_the_end) + out.len() as u64);
    }
}
