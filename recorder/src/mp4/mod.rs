mod atom;
mod h264;
mod hevc;
pub(crate) mod nal;
mod opus;
mod track;
mod video;

use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

use anyhow::Result;

use crate::replay::Clip;
use atom::{Put, atom, container, full, matrix};
use track::Track;

const MOVIE_TIMESCALE: u32 = 1000;
const MDAT_HEADER: u64 = 16;

pub fn write(path: &Path, clip: &Clip) -> Result<()> {
    let mut tracks = vec![Track::video(clip)?];
    for (audio, packets) in &clip.audio {
        if !packets.is_empty() {
            tracks.push(Track::audio(audio, packets, clip.frames[0].pts));
        }
    }
    let order = interleave(&tracks);
    let file_type = file_type();
    let unplaced = movie(&tracks);
    let data_start = (file_type.len() + unplaced.len()) as u64 + MDAT_HEADER;
    let mut offset = data_start;
    for &(track, sample) in &order {
        tracks[track].offsets[sample] = offset;
        offset += u64::from(tracks[track].sizes[sample]);
    }
    let movie = movie(&tracks);

    let mut file = BufWriter::with_capacity(1 << 20, File::create(path)?);
    file.write_all(&file_type)?;
    file.write_all(&movie)?;
    file.write_all(&1u32.to_be_bytes())?;
    file.write_all(b"mdat")?;
    file.write_all(&(offset - data_start + MDAT_HEADER).to_be_bytes())?;
    for (track, sample) in order {
        tracks[track].write_sample(sample, &mut file)?;
    }
    file.flush()?;
    Ok(())
}

fn interleave(tracks: &[Track]) -> Vec<(usize, usize)> {
    let mut order: Vec<_> = tracks
        .iter()
        .enumerate()
        .flat_map(|(track, samples)| (0..samples.sizes.len()).map(move |sample| (track, sample)))
        .collect();
    order.sort_by_key(|&(track, sample)| tracks[track].presentation(sample));
    order
}

fn file_type() -> Vec<u8> {
    atom(b"ftyp", |bytes| {
        bytes.extend_from_slice(b"isom");
        bytes.u32(0x200);
        for brand in [b"isom", b"iso2", b"mp41"] {
            bytes.extend_from_slice(brand);
        }
    })
}

fn movie(tracks: &[Track]) -> Vec<u8> {
    let duration = tracks
        .iter()
        .map(|track| track.movie_duration(MOVIE_TIMESCALE))
        .max()
        .unwrap_or(0);
    let header = full(b"mvhd", 0, 0, |bytes| {
        bytes.zeros(8);
        bytes.u32(MOVIE_TIMESCALE);
        bytes.u32(duration as u32);
        bytes.u32(0x0001_0000);
        bytes.u16(0x0100);
        bytes.zeros(10);
        matrix(bytes);
        bytes.zeros(24);
        bytes.u32(tracks.len() as u32 + 1);
    });
    container(
        b"moov",
        std::iter::once(header).chain(
            tracks
                .iter()
                .enumerate()
                .map(|(index, track)| track.atom(index as u32 + 1, MOVIE_TIMESCALE)),
        ),
    )
}
