use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
};

use anyhow::{Result, anyhow, bail};

use super::clip::name;
use crate::{
    encode::{Audio, Packet, Settings},
    mp4::Writer,
};

enum Event {
    Video(Settings),
    Audio(Audio),
    Frame(Packet),
    Sound(usize, Packet),
}

pub struct Recording {
    events: Sender<Event>,
    thread: JoinHandle<Result<Vec<PathBuf>>>,
}

impl Recording {
    pub fn start(
        folder: PathBuf,
        path: PathBuf,
        video: Option<Settings>,
        audio: Vec<Audio>,
    ) -> Result<Self> {
        let (events, received) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("kadar-recording".into())
            .spawn(move || write(folder, path, video, audio, received))?;
        Ok(Self { events, thread })
    }

    pub fn video(&self, settings: Settings) {
        self.send(Event::Video(settings));
    }

    pub fn audio(&self, format: Audio) {
        self.send(Event::Audio(format));
    }

    pub fn frame(&self, packet: Packet) {
        self.send(Event::Frame(packet));
    }

    pub fn sound(&self, track: usize, packet: Packet) {
        self.send(Event::Sound(track, packet));
    }

    pub fn finish(self) -> Result<Vec<PathBuf>> {
        drop(self.events);
        self.thread
            .join()
            .map_err(|_| anyhow!("the recording writer panicked"))?
    }

    fn send(&self, event: Event) {
        let _ = self.events.send(event);
    }
}

fn write(
    folder: PathBuf,
    mut path: PathBuf,
    video: Option<Settings>,
    mut audio: Vec<Audio>,
    events: Receiver<Event>,
) -> Result<Vec<PathBuf>> {
    let mut parts = Vec::new();
    let mut writer = video.map(|video| Writer::new(path.clone(), video, &audio));
    for event in events {
        match event {
            Event::Video(video) => {
                if let Some(finished) = writer.take_if(|writer| !writer.is_empty()) {
                    finished.finish()?;
                    parts.push(std::mem::replace(&mut path, folder.join(name())));
                }
                writer = Some(Writer::new(path.clone(), video, &audio));
            }
            Event::Audio(format) => {
                audio.push(format);
                if let Some(writer) = &mut writer {
                    writer.add_audio(format);
                }
            }
            Event::Frame(packet) => {
                if let Some(writer) = &mut writer {
                    writer.push_frame(packet)?;
                }
            }
            Event::Sound(track, packet) => {
                if let Some(writer) = &mut writer {
                    writer.push_audio(track, packet)?;
                }
            }
        }
    }
    if let Some(writer) = writer.filter(|writer| !writer.is_empty()) {
        writer.finish()?;
        parts.push(path);
    }
    if parts.is_empty() {
        bail!("nothing was recorded");
    }
    Ok(parts)
}
