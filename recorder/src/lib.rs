pub mod cue;
mod encode;
#[cfg(target_os = "linux")]
mod linux;
mod mp4;
mod output;
mod settings;
#[cfg(target_os = "windows")]
mod windows;

use std::path::PathBuf;

use anyhow::Result;

pub use encode::Quality;
pub use settings::{Game, Settings};

#[cfg(target_os = "windows")]
use self::windows::Session;
#[cfg(target_os = "linux")]
use linux::Session;

/// A window on screen that Kadar could record instead of a game it found.
#[derive(Clone, Default)]
pub struct OpenWindow {
    pub title: String,
    pub app_id: String,
    /// The window's handle where the platform names windows by one.
    pub handle: Option<isize>,
}

/// The windows open on screen, top-most first where the platform says.
pub async fn windows() -> Result<Vec<OpenWindow>> {
    #[cfg(target_os = "linux")]
    return linux::windows().await;
    #[cfg(target_os = "windows")]
    return Ok(self::windows::windows());
}

pub struct Recorder(Session);

impl Recorder {
    pub async fn start(settings: Settings) -> Result<Self> {
        Ok(Self(Session::start(settings).await?))
    }

    pub async fn save(&self) -> Result<PathBuf> {
        self.0.clips().save().await
    }

    pub async fn start_recording(&self) -> Result<PathBuf> {
        self.0.clips().start_recording().await
    }

    pub async fn stop_recording(&self) -> Result<Vec<PathBuf>> {
        self.0.clips().stop_recording().await
    }

    pub fn first_frame(&self) -> impl Future<Output = ()> + Send + 'static {
        self.0.clips().first_frame()
    }

    /// Whether the game fills the screen but Kadar can't see it.
    #[cfg(target_os = "windows")]
    pub fn blind(&self) -> tokio::sync::watch::Receiver<bool> {
        self.0.blind()
    }

    pub fn ended(&self) -> impl Future<Output = Result<()>> + Send + 'static {
        self.0.ended()
    }

    pub async fn stop(self) -> Result<()> {
        self.0.stop().await
    }
}
