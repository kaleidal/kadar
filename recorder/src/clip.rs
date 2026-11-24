use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use anyhow::{Context, Result};
use jpeg_encoder::{ColorType, Encoder};
use tokio::sync::oneshot;

use crate::{
    mp4,
    replay::{Clip, Replay},
};

const SIDECARS: &str = ".kadar";
const THUMBNAIL_QUALITY: u8 = 85;

pub struct Thumbnail {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub type Snapshot = Arc<dyn Fn(oneshot::Sender<Thumbnail>) + Send + Sync>;

#[derive(Clone)]
pub struct Clips {
    pub replay: Arc<Mutex<Replay>>,
    pub folder: PathBuf,
    pub length: Duration,
    pub snapshot: Snapshot,
}

impl Clips {
    pub async fn save(&self) -> Result<PathBuf> {
        let clip = self
            .replay
            .lock()
            .expect("replay buffer is poisoned")
            .last(self.length)
            .context("nothing has been recorded yet")?;
        let (reply, thumbnail) = oneshot::channel();
        (self.snapshot)(reply);
        let thumbnail = thumbnail.await.ok();
        let path = self.folder.join(name());
        tokio::task::spawn_blocking(move || write(&path, &clip, thumbnail).map(|()| path)).await?
    }
}

fn name() -> String {
    jiff::ZonedDateTime::now()
        .strftime("%Y-%m-%d %H-%M-%S.mp4")
        .to_string()
}

fn write(path: &Path, clip: &Clip, thumbnail: Option<Thumbnail>) -> Result<()> {
    let folder = path.parent().expect("clip path has a folder");
    let sidecars = folder.join(SIDECARS);
    fs::create_dir_all(&sidecars)?;
    if let Some(thumbnail) = thumbnail {
        let mut jpeg = Vec::new();
        Encoder::new(&mut jpeg, THUMBNAIL_QUALITY).encode(
            &thumbnail.pixels,
            thumbnail.width as u16,
            thumbnail.height as u16,
            ColorType::Rgba,
        )?;
        let stem = path
            .file_stem()
            .expect("clip names have a stem")
            .to_string_lossy();
        fs::write(sidecars.join(format!("{stem}.jpg")), jpeg)?;
    }
    let partial = path.with_extension("mp4.part");
    mp4::write(&partial, clip)?;
    fs::rename(&partial, path)?;
    Ok(())
}
