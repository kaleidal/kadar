use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use kadar_export::preview;
use sabine::prelude::*;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{clip_path, failed, probe, sidecar};

const FRAME_HEIGHT: u32 = 90;
const THUMBNAIL_HEIGHT: u32 = 360;
const SCRUB_HEIGHT: u32 = 240;
const SCRUB_FRAMES: f64 = 24.0;
const MOST_FRAMES: f64 = 240.0;
const WIDEST_SPRITE: f64 = 65_000.0;
const PEAKS_PER_SECOND: u32 = 50;

#[derive(Deserialize, Type)]
pub struct Preview {
    path: String,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Filmstrip {
    image: String,
    #[serde(flatten)]
    layout: Layout,
}

#[derive(Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    frames: u32,
    frame_width: u32,
    frame_height: u32,
    every: f64,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Waveforms {
    per_second: u32,
    tracks: Vec<Vec<u8>>,
}

pub async fn filmstrip(request: Preview) -> Result<Filmstrip, CommandError> {
    let clip = clip_path(&request.path)?;
    blocking(move || {
        let probe = probe::read(&clip).map_err(|error| failed("Couldn't read the clip", error))?;
        let frame_width =
            f64::from(FRAME_HEIGHT) * f64::from(probe.width) / f64::from(probe.height.max(1));
        let frames = MOST_FRAMES.min((WIDEST_SPRITE / frame_width).floor());
        sprite(
            &clip,
            "strip",
            FRAME_HEIGHT,
            (probe.duration / frames).ceil().max(1.0),
        )
    })
    .await
}

/// Fewer, sharper frames than the filmstrip, for skimming a clip from the library.
pub async fn scrubber(request: Preview) -> Result<Filmstrip, CommandError> {
    let clip = clip_path(&request.path)?;
    blocking(move || {
        let probe = probe::read(&clip).map_err(|error| failed("Couldn't read the clip", error))?;
        sprite(
            &clip,
            "scrub",
            SCRUB_HEIGHT,
            (probe.duration / SCRUB_FRAMES).max(1.0),
        )
    })
    .await
}

fn sprite(clip: &Path, kind: &str, height: u32, every: f64) -> Result<Filmstrip, CommandError> {
    let image = sidecar::path(clip, &format!("{kind}.jpg"));
    let notes = sidecar::path(clip, &format!("{kind}.json"));
    let filmstrip = |layout| Filmstrip {
        image: image.to_string_lossy().into_owned(),
        layout,
    };
    if fresh(clip, &notes)
        && let Some(layout) = fs::read(&notes)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
    {
        return Ok(filmstrip(layout));
    }
    let strip = preview::filmstrip(clip, height, Duration::from_secs_f64(every))
        .map_err(|error| CommandError::new(format!("Couldn't make the filmstrip: {error:#}")))?;
    let layout = Layout {
        frames: strip.frames,
        frame_width: strip.frame_width,
        frame_height: strip.frame_height,
        every: strip.every.as_secs_f64(),
    };
    store(&image, &strip.jpeg)?;
    store(
        &notes,
        &serde_json::to_vec(&layout).expect("filmstrips serialize"),
    )?;
    Ok(filmstrip(layout))
}

pub async fn waveforms(request: Preview) -> Result<Waveforms, CommandError> {
    let clip = clip_path(&request.path)?;
    blocking(move || {
        let peaks = sidecar::path(&clip, "peaks");
        if fresh(&clip, &peaks)
            && let Some(tracks) = fs::read(&peaks).ok().and_then(|bytes| decode(&bytes))
        {
            return Ok(Waveforms {
                per_second: PEAKS_PER_SECOND,
                tracks,
            });
        }
        let tracks = preview::waveforms(&clip, PEAKS_PER_SECOND)
            .map_err(|error| CommandError::new(format!("Couldn't read the audio: {error:#}")))?;
        store(&peaks, &encode(&tracks))?;
        Ok(Waveforms {
            per_second: PEAKS_PER_SECOND,
            tracks,
        })
    })
    .await
}

/// Makes a thumbnail for a clip that has none, such as one brought over from
/// Medal without its own, and says where it is.
pub async fn thumbnail(request: Preview) -> Result<String, CommandError> {
    let clip = clip_path(&request.path)?;
    blocking(move || make_thumbnail(&clip).map(|path| path.to_string_lossy().into_owned())).await
}

/// A thumbnail from a frame near the clip's start: a filmstrip one frame long.
pub fn make_thumbnail(clip: &Path) -> Result<PathBuf, CommandError> {
    if let Some(existing) = sidecar::thumbnail(clip) {
        return Ok(existing);
    }
    let strip = preview::filmstrip(clip, THUMBNAIL_HEIGHT, Duration::from_secs(24 * 60 * 60))
        .map_err(|error| CommandError::new(format!("Couldn't make a thumbnail: {error:#}")))?;
    let path = sidecar::path(clip, "jpg");
    store(&path, &strip.jpeg)?;
    Ok(path)
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    sabine::async_runtime()
        .spawn_blocking(work)
        .await
        .map_err(|_| CommandError::new("The preview stopped unexpectedly"))?
}

fn fresh(clip: &Path, cached: &Path) -> bool {
    let modified = |path: &Path| fs::metadata(path).and_then(|metadata| metadata.modified());
    matches!((modified(clip), modified(cached)), (Ok(clip), Ok(cached)) if cached >= clip)
}

fn store(path: &Path, bytes: &[u8]) -> Result<(), CommandError> {
    fs::create_dir_all(path.parent().expect("sidecars live in a folder"))
        .and_then(|()| fs::write(path, bytes))
        .map_err(|error| failed("Couldn't keep the preview", error))
}

fn encode(tracks: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = vec![tracks.len() as u8];
    for track in tracks {
        bytes.extend_from_slice(&(track.len() as u32).to_le_bytes());
        bytes.extend_from_slice(track);
    }
    bytes
}

fn decode(bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
    let (&count, mut rest) = bytes.split_first()?;
    (0..count)
        .map(|_| {
            let (length, tail) = rest.split_first_chunk::<4>()?;
            let (track, tail) = tail.split_at_checked(u32::from_le_bytes(*length) as usize)?;
            rest = tail;
            Some(track.to_vec())
        })
        .collect()
}
