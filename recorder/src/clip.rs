use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};

use crate::{
    mp4,
    replay::{Clip, Replay},
};

#[derive(Clone)]
pub struct Clips {
    pub replay: Arc<Mutex<Replay>>,
    pub folder: PathBuf,
    pub length: Duration,
}

impl Clips {
    pub async fn save(&self) -> Result<PathBuf> {
        let clip = self
            .replay
            .lock()
            .expect("replay buffer is poisoned")
            .last(self.length)
            .context("nothing has been recorded yet")?;
        let path = self.folder.join(name());
        tokio::task::spawn_blocking(move || write(&path, &clip).map(|()| path)).await?
    }
}

fn name() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock is before 1970")
        .as_secs();
    format!("Clip {seconds}.mp4")
}

fn write(path: &Path, clip: &Clip) -> Result<()> {
    fs::create_dir_all(path.parent().expect("clip path has a folder"))?;
    let partial = path.with_extension("mp4.part");
    mp4::write(&partial, clip)?;
    fs::rename(&partial, path)?;
    Ok(())
}
