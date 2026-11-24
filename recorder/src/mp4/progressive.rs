use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
    time::Duration,
};

use anyhow::Result;

use super::{
    MOVIE_TIMESCALE, file_type, movie,
    track::{Track, frame_durations},
};
use crate::{
    encode::{Packet, opus::FRAME_SAMPLES},
    output::Clip,
};

const MDAT_HEADER: u64 = 16;

struct Samples<'a> {
    track: Track,
    packets: &'a [Packet],
    durations: Vec<u32>,
    keyframes: Option<Vec<u32>>,
    sizes: Vec<u32>,
    offsets: Vec<u64>,
}

impl<'a> Samples<'a> {
    fn new(track: Track, packets: &'a [Packet], durations: Vec<u32>) -> Self {
        let keyframes = track.is_video().then(|| {
            packets
                .iter()
                .enumerate()
                .filter(|(_, packet)| packet.keyframe)
                .map(|(index, _)| index as u32 + 1)
                .collect()
        });
        let sizes = packets
            .iter()
            .map(|packet| track.sample_size(&packet.data))
            .collect();
        Self {
            track,
            packets,
            durations,
            keyframes,
            sizes,
            offsets: vec![0; packets.len()],
        }
    }

    fn duration(&self) -> u64 {
        self.durations.iter().copied().map(u64::from).sum()
    }

    fn atom(&self, id: u32) -> Vec<u8> {
        self.track.atom(
            id,
            MOVIE_TIMESCALE,
            self.duration(),
            super::tables(
                &self.durations,
                self.keyframes.as_deref(),
                &self.sizes,
                &self.offsets,
            ),
        )
    }
}

pub fn write(path: &Path, clip: &Clip) -> Result<()> {
    let frames = clip.frames.as_slice();
    let begins = frames[0].pts;
    let times: Vec<Duration> = frames.iter().map(|frame| frame.pts).collect();
    let end = times[times.len() - 1] + Duration::from_secs(1) / clip.video.framerate;
    let mut tracks = vec![Samples::new(
        Track::video(&clip.video, &frames[0].data)?,
        frames,
        frame_durations(&times, begins, end),
    )];
    for (audio, packets) in &clip.audio {
        if let Some(first) = packets.first() {
            tracks.push(Samples::new(
                Track::audio(audio, first.pts, begins),
                packets,
                vec![FRAME_SAMPLES as u32; packets.len()],
            ));
        }
    }
    let order = interleave(&tracks);
    let file_type = file_type();
    let data_start = (file_type.len() + header(&tracks).len()) as u64 + MDAT_HEADER;
    let mut offset = data_start;
    for &(track, sample) in &order {
        tracks[track].offsets[sample] = offset;
        offset += u64::from(tracks[track].sizes[sample]);
    }

    let mut file = BufWriter::with_capacity(1 << 20, File::create(path)?);
    file.write_all(&file_type)?;
    file.write_all(&header(&tracks))?;
    file.write_all(&1u32.to_be_bytes())?;
    file.write_all(b"mdat")?;
    file.write_all(&(offset - data_start + MDAT_HEADER).to_be_bytes())?;
    for (track, sample) in order {
        let samples = &tracks[track];
        samples
            .track
            .write_sample(&samples.packets[sample].data, &mut file)?;
    }
    file.flush()?;
    Ok(())
}

fn header(tracks: &[Samples]) -> Vec<u8> {
    let duration = tracks
        .iter()
        .map(|samples| {
            samples
                .track
                .movie_duration(samples.duration(), MOVIE_TIMESCALE)
        })
        .max()
        .unwrap_or(0);
    let traks = tracks
        .iter()
        .enumerate()
        .map(|(index, samples)| samples.atom(index as u32 + 1));
    movie(duration, tracks.len(), traks)
}

fn interleave(tracks: &[Samples]) -> Vec<(usize, usize)> {
    let mut order: Vec<_> = tracks
        .iter()
        .enumerate()
        .flat_map(|(track, samples)| (0..samples.packets.len()).map(move |sample| (track, sample)))
        .collect();
    order.sort_by_key(|&(track, sample)| tracks[track].packets[sample].pts);
    order
}
