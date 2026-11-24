use std::{path::PathBuf, time::Duration};

use anyhow::{Context, Result};

pub const APP_ID: &str = "al.kaleid.Kadar";

pub struct Settings {
    pub replay: Duration,
    pub framerate: u32,
    pub microphone: bool,
    pub clips: PathBuf,
    pub state: PathBuf,
}

impl Settings {
    pub fn load() -> Result<Self> {
        let videos = dirs::video_dir().context("there's no videos folder")?;
        let state = dirs::state_dir()
            .or_else(dirs::data_local_dir)
            .context("there's no folder for app state")?;
        Ok(Self {
            replay: Duration::from_secs(60),
            framerate: 60,
            microphone: true,
            clips: videos.join("Kadar"),
            state: state.join("kadar"),
        })
    }
}
