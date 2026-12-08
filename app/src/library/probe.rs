use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

use serde::Serialize;
use specta::Type;

/// The handler name muxers give an audio track that has no name of its own.
const DEFAULT_HANDLER_NAME: &str = "SoundHandler";

pub struct Probe {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub audio: Vec<AudioTrack>,
}

#[derive(Clone, Serialize, Type)]
pub struct AudioTrack {
    pub name: String,
    pub kind: TrackKind,
}

/// What an audio track holds. Medal and others store every source mixed
/// together next to each source on its own, and sometimes the same sound
/// twice. Kadar plays and exports the sources, falling back to the mix only
/// when there's nothing else.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TrackKind {
    Source,
    /// Every other track mixed together.
    Mix,
    /// The same samples as an earlier track.
    Copy,
}

/// An audio track before it's known what it holds.
struct Heard<'a> {
    name: String,
    enabled: bool,
    sizes: &'a [u8],
}

pub fn read(path: &Path) -> io::Result<Probe> {
    let movie = movie(&mut File::open(path)?)?;
    let mut probe = Probe {
        duration: 0.0,
        width: 0,
        height: 0,
        audio: Vec::new(),
    };
    let mut heard = Vec::new();
    for (kind, body) in boxes(&movie) {
        match kind {
            b"mvhd" => probe.duration = duration(body).unwrap_or(0.0),
            b"trak" => track(body, &mut probe, &mut heard),
            _ => {}
        }
    }
    probe.audio = sort(heard);
    Ok(probe)
}

/// Tells mixes and copies from sources. A mix is named "All Audio", or, in a
/// file whose tracks have no names, is the one track switched on.
fn sort(heard: Vec<Heard>) -> Vec<AudioTrack> {
    let named = heard.iter().any(|track| !track.name.is_empty());
    let switched_on = heard.iter().filter(|track| track.enabled).count();
    let kinds: Vec<TrackKind> = heard
        .iter()
        .enumerate()
        .map(|(index, track)| {
            if !track.sizes.is_empty()
                && heard[..index]
                    .iter()
                    .any(|earlier| earlier.sizes == track.sizes)
            {
                TrackKind::Copy
            } else if track.name.eq_ignore_ascii_case("all audio")
                || (!named && heard.len() > 1 && switched_on == 1 && track.enabled)
            {
                TrackKind::Mix
            } else {
                TrackKind::Source
            }
        })
        .collect();
    heard
        .into_iter()
        .zip(kinds)
        .map(|(track, kind)| AudioTrack {
            name: track.name,
            kind,
        })
        .collect()
}

fn movie(file: &mut File) -> io::Result<Vec<u8>> {
    loop {
        let mut header = [0; 8];
        file.read_exact(&mut header)?;
        let size = u64::from(u32::from_be_bytes(
            header[..4].try_into().expect("four bytes"),
        ));
        let (size, header_size) = match size {
            1 => {
                let mut large = [0; 8];
                file.read_exact(&mut large)?;
                (u64::from_be_bytes(large), 16)
            }
            _ => (size, 8),
        };
        if size < header_size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not an MP4 file",
            ));
        }
        if &header[4..] == b"moov" {
            let mut body = vec![0; (size - header_size) as usize];
            file.read_exact(&mut body)?;
            return Ok(body);
        }
        file.seek(SeekFrom::Current((size - header_size) as i64))?;
    }
}

fn boxes(data: &[u8]) -> impl Iterator<Item = (&[u8; 4], &[u8])> {
    let mut rest = data;
    std::iter::from_fn(move || {
        let size = u32::from_be_bytes(rest.get(..4)?.try_into().ok()?) as usize;
        let kind = rest.get(4..8)?.try_into().ok()?;
        let body = rest.get(8..size)?;
        rest = &rest[size..];
        Some((kind, body))
    })
}

fn duration(header: &[u8]) -> Option<f64> {
    let (timescale, duration) = match header.first()? {
        1 => (
            u32_at(header, 20)?,
            u64::from_be_bytes(header.get(24..32)?.try_into().ok()?),
        ),
        _ => (u32_at(header, 12)?, u64::from(u32_at(header, 16)?)),
    };
    (timescale > 0).then(|| duration as f64 / f64::from(timescale))
}

/// Reads one track, adding it to `heard` if it's audio.
fn track<'a>(body: &'a [u8], probe: &mut Probe, heard: &mut Vec<Heard<'a>>) {
    let mut size = None;
    let mut handler = None;
    let mut enabled = true;
    let mut sizes = None;
    let mut title = None;
    for (kind, child) in boxes(body) {
        match kind {
            b"tkhd" if child.len() >= 8 => {
                enabled = child[3] & 1 == 1;
                let end = child.len();
                size = Some((
                    u32_at(child, end - 8).unwrap_or(0) >> 16,
                    u32_at(child, end - 4).unwrap_or(0) >> 16,
                ));
            }
            b"mdia" => {
                handler = find(child, b"hdlr");
                sizes = find(child, b"minf")
                    .and_then(|minf| find(minf, b"stbl"))
                    .and_then(|stbl| find(stbl, b"stsz"));
            }
            b"udta" => title = find(child, b"name").map(text),
            _ => {}
        }
    }
    let Some(handler) = handler.filter(|handler| handler.len() >= 24) else {
        return;
    };
    match &handler[8..12] {
        b"vide" => (probe.width, probe.height) = size.unwrap_or_default(),
        b"soun" => {
            let name = title
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| text(&handler[24..]));
            let name = if name == DEFAULT_HANDLER_NAME {
                String::new()
            } else {
                name
            };
            heard.push(Heard {
                name,
                enabled,
                sizes: sizes.unwrap_or_default(),
            });
        }
        _ => {}
    }
}

fn find<'a>(data: &'a [u8], wanted: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(data)
        .find(|(kind, _)| *kind == wanted)
        .map(|(_, body)| body)
}

fn text(bytes: &[u8]) -> String {
    let end = bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_owned()
}

fn u32_at(data: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        data.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(name: &str, enabled: bool, sizes: &'static [u8]) -> Heard<'static> {
        Heard {
            name: name.to_owned(),
            enabled,
            sizes,
        }
    }

    fn kinds(tracks: Vec<Heard>) -> Vec<TrackKind> {
        sort(tracks).into_iter().map(|track| track.kind).collect()
    }

    #[test]
    fn tells_the_mix_by_name() {
        let tracks = vec![
            heard("All Audio", true, b"a"),
            heard("Game", false, b"b"),
            heard("Microphone", false, b"c"),
        ];
        assert_eq!(
            kinds(tracks),
            [TrackKind::Mix, TrackKind::Source, TrackKind::Source]
        );
    }

    #[test]
    fn tells_an_unnamed_mix_by_the_one_track_switched_on() {
        let tracks = vec![
            heard("", true, b"a"),
            heard("", false, b"b"),
            heard("", false, b"c"),
        ];
        assert_eq!(
            kinds(tracks),
            [TrackKind::Mix, TrackKind::Source, TrackKind::Source]
        );
    }

    #[test]
    fn leaves_named_tracks_switched_on_alone() {
        let tracks = vec![heard("Desktop", true, b"a"), heard("Game", false, b"b")];
        assert_eq!(kinds(tracks), [TrackKind::Source, TrackKind::Source]);
    }

    #[test]
    fn finds_copies() {
        let tracks = vec![heard("All Audio", true, b"a"), heard("Game", false, b"a")];
        assert_eq!(kinds(tracks), [TrackKind::Mix, TrackKind::Copy]);
    }

    #[test]
    fn a_lone_track_is_a_source() {
        assert_eq!(kinds(vec![heard("", true, b"a")]), [TrackKind::Source]);
    }
}
