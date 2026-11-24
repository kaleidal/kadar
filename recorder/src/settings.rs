use std::{path::PathBuf, time::Duration};

use crate::encode::Quality;

#[derive(Clone)]
pub struct Settings {
    pub replay: Duration,
    pub framerate: u32,
    pub quality: Quality,
    pub microphone: bool,
    pub window: Option<isize>,
    pub clips: PathBuf,
    pub state: PathBuf,
}
