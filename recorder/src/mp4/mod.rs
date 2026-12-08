mod atom;
mod fragmented;
pub(crate) mod h264;
pub(crate) mod hevc;
pub(crate) mod nal;
mod opus;
mod progressive;
mod track;
mod video;

use atom::{Put, atom, container, full, matrix};

pub use fragmented::Writer;
pub use progressive::write;

const MOVIE_TIMESCALE: u32 = 1000;

fn file_type() -> Vec<u8> {
    atom(b"ftyp", |bytes| {
        bytes.extend_from_slice(b"isom");
        bytes.u32(0x200);
        for brand in [b"isom", b"iso2", b"iso6", b"mp41"] {
            bytes.extend_from_slice(brand);
        }
    })
}

fn movie(duration: u64, tracks: usize, children: impl IntoIterator<Item = Vec<u8>>) -> Vec<u8> {
    let header = full(b"mvhd", 0, 0, |bytes| {
        bytes.zeros(8);
        bytes.u32(MOVIE_TIMESCALE);
        bytes.u32(duration as u32);
        bytes.u32(0x0001_0000);
        bytes.u16(0x0100);
        bytes.zeros(10);
        matrix(bytes);
        bytes.zeros(24);
        bytes.u32(tracks as u32 + 1);
    });
    container(b"moov", std::iter::once(header).chain(children))
}

fn tables(
    durations: &[u32],
    keyframes: Option<&[u32]>,
    sizes: &[u32],
    offsets: &[u64],
) -> Vec<Vec<u8>> {
    let mut tables = vec![full(b"stts", 0, 0, |bytes| {
        let runs = runs(durations);
        bytes.u32(runs.len() as u32);
        for (count, duration) in runs {
            bytes.u32(count);
            bytes.u32(duration);
        }
    })];
    if let Some(keyframes) = keyframes {
        tables.push(full(b"stss", 0, 0, |bytes| {
            bytes.u32(keyframes.len() as u32);
            keyframes.iter().for_each(|keyframe| bytes.u32(*keyframe));
        }));
    }
    tables.push(full(b"stsc", 0, 0, |bytes| {
        let chunked = !sizes.is_empty();
        bytes.u32(u32::from(chunked));
        if chunked {
            bytes.u32(1);
            bytes.u32(1);
            bytes.u32(1);
        }
    }));
    tables.push(full(b"stsz", 0, 0, |bytes| {
        bytes.u32(0);
        bytes.u32(sizes.len() as u32);
        sizes.iter().for_each(|size| bytes.u32(*size));
    }));
    tables.push(full(b"co64", 0, 0, |bytes| {
        bytes.u32(offsets.len() as u32);
        offsets.iter().for_each(|offset| bytes.u64(*offset));
    }));
    tables
}

fn runs(durations: &[u32]) -> Vec<(u32, u32)> {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for &duration in durations {
        match runs.last_mut() {
            Some((count, last)) if *last == duration => *count += 1,
            _ => runs.push((1, duration)),
        }
    }
    runs
}
