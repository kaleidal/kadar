use std::{path::PathBuf, time::Duration};

use crate::encode::Quality;

#[derive(Clone)]
pub struct Settings {
    pub replay: Duration,
    pub framerate: u32,
    pub quality: Quality,
    pub microphone: bool,
    pub window: Option<isize>,
    pub game: Option<Game>,
    pub clips: PathBuf,
    pub state: PathBuf,
}

#[derive(Clone)]
pub struct Game {
    pub name: String,
    pub app_ids: Vec<String>,
}
