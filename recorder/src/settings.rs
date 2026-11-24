use std::{path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct Settings {
    pub replay: Duration,
    pub framerate: u32,
    pub microphone: bool,
    pub window: Option<isize>,
    pub game: Option<Game>,
    pub clips: PathBuf,
    pub state: PathBuf,
}

#[derive(Clone)]
pub struct Game {
    pub steam_app: u32,
    pub name: String,
}
