use std::{path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct Settings {
    pub replay: Duration,
    pub framerate: u32,
    pub microphone: bool,
    pub window: Option<isize>,
    pub clips: PathBuf,
    pub state: PathBuf,
}
