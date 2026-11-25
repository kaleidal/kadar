use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use anyhow::{Context, Result, bail};
use jpeg_encoder::{ColorType, Encoder};
use tokio::sync::oneshot;

use super::{Output, recording::Recording};
use crate::mp4;

const SIDECARS: &str = ".kadar";
const THUMBNAIL_QUALITY: u8 = 85;

pub struct Thumbnail {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub type Snapshot = Arc<dyn Fn(oneshot::Sender<Thumbnail>) + Send + Sync>;

pub struct Clips {
    pub output: Arc<Mutex<Output>>,
    pub folder: PathBuf,
    pub length: Duration,
    pub snapshot: Snapshot,
}

impl Clips {
    pub async fn save(&self) -> Result<PathBuf> {
        let clip = self
            .output()
            .replay
            .last(self.length)
            .context("nothing has been recorded yet")?;
        let thumbnail = self.thumbnail().await;
        let path = self.folder.join(name());
        tokio::task::spawn_blocking(move || {
            fs::create_dir_all(path.parent().expect("clips live in a folder"))?;
            if let Some(thumbnail) = thumbnail {
                save_thumbnail(&path, &thumbnail)?;
            }
            let partial = path.with_extension("mp4.part");
            mp4::write(&partial, &clip)?;
            fs::rename(&partial, &path)?;
            Ok(path)
        })
        .await?
    }

    pub async fn start_recording(&self) -> Result<PathBuf> {
        fs::create_dir_all(&self.folder)?;
        let path = self.folder.join(name());
        {
            let mut output = self.output();
            if output.recording.is_some() {
                bail!("Kadar is already recording");
            }
            output.recording = Some(Recording::start(
                self.folder.clone(),
                path.clone(),
                output.video,
                output.audio.clone(),
            )?);
        }
        if let Some(thumbnail) = self.thumbnail().await {
            let path = path.clone();
            tokio::task::spawn_blocking(move || save_thumbnail(&path, &thumbnail)).await??;
        }
        Ok(path)
    }

    pub async fn stop_recording(&self) -> Result<Vec<PathBuf>> {
        let recording = self
            .output()
            .recording
            .take()
            .context("Kadar isn't recording")?;
        let thumbnail = self.thumbnail().await;
        tokio::task::spawn_blocking(move || {
            let parts = recording.finish()?;
            if let Some(thumbnail) = thumbnail {
                for part in parts.iter().filter(|part| !thumbnail_path(part).exists()) {
                    save_thumbnail(part, &thumbnail)?;
                }
            }
            Ok(parts)
        })
        .await?
    }

    pub fn first_frame(&self) -> impl Future<Output = ()> + Send + 'static {
        let mut seen = self.output().seen();
        async move {
            let _ = seen.wait_for(|seen| *seen).await;
        }
    }

    fn output(&self) -> MutexGuard<'_, Output> {
        self.output.lock().expect("the output is poisoned")
    }

    async fn thumbnail(&self) -> Option<Thumbnail> {
        let (reply, thumbnail) = oneshot::channel();
        (self.snapshot)(reply);
        thumbnail.await.ok()
    }
}

pub fn name() -> String {
    jiff::ZonedDateTime::now()
        .strftime("%Y-%m-%d %H-%M-%S.mp4")
        .to_string()
}

fn thumbnail_path(clip: &Path) -> PathBuf {
    let stem = clip
        .file_stem()
        .expect("clip names have a stem")
        .to_string_lossy();
    clip.with_file_name(SIDECARS).join(format!("{stem}.jpg"))
}

fn save_thumbnail(clip: &Path, thumbnail: &Thumbnail) -> Result<()> {
    let path = thumbnail_path(clip);
    fs::create_dir_all(path.parent().expect("thumbnails live in a folder"))?;
    let mut jpeg = Vec::new();
    Encoder::new(&mut jpeg, THUMBNAIL_QUALITY).encode(
        &thumbnail.pixels,
        thumbnail.width as u16,
        thumbnail.height as u16,
        ColorType::Rgba,
    )?;
    fs::write(path, jpeg)?;
    Ok(())
}
