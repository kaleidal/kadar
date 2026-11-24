mod audio;
mod capture;
mod format;
mod gpu;
mod hotkey;
mod pipeline;
mod portal;
mod service;
mod video;

use std::sync::{Arc, Mutex};

use anyhow::Result;

use crate::{
    clip::Clips,
    replay::Replay,
    settings::{APP_ID, Settings},
};
use portal::Screen;

pub async fn run(settings: Settings) -> Result<()> {
    ashpd::register_host_app(APP_ID.try_into()?).await?;
    let replay = Arc::new(Mutex::new(Replay::new(settings.replay)));
    let (snapshots, snapshot_requests) = pipewire::channel::channel();
    let clips = Clips {
        replay: replay.clone(),
        folder: settings.clips.clone(),
        length: settings.replay,
        snapshot: Arc::new(move |reply| {
            let _ = snapshots.send(reply);
        }),
    };
    let (screen, source) = Screen::share(&settings.state).await?;
    let (quit, quitting) = pipewire::channel::channel();
    let capture = capture::Capture {
        screen: source,
        framerate: settings.framerate,
        microphone: settings.microphone,
        replay,
        snapshots: snapshot_requests,
    };
    let mut capture = tokio::task::spawn_blocking(move || capture::run(capture, quitting));
    let service = service::Service::start(clips).await?;
    let hotkey = tokio::spawn(hotkey::listen(service));

    let captured = tokio::select! {
        captured = &mut capture => captured,
        hotkey = hotkey => {
            hotkey??;
            let _ = quit.send(());
            capture.await
        }
        signal = tokio::signal::ctrl_c() => {
            signal?;
            let _ = quit.send(());
            capture.await
        }
    };
    screen.stop().await?;
    captured?
}
