use std::{
    sync::{Mutex, OnceLock},
    thread,
    time::Duration,
};

use sabine::{
    BridgeEventEmitter, SabineOverlay, SabineOverlayAnchor, SabineProcessHandle, WindowId,
    prelude::*,
};

use crate::desktop;

const SHOWN: Duration = Duration::from_millis(4200);

#[derive(Clone, Copy)]
pub enum Notice {
    Clipping,
    Saved,
    Recording,
    Recorded,
}

impl Notice {
    fn page(self, game: &str) -> String {
        let shortcut = serde_json::to_string(desktop::registered()).expect("shortcuts serialize");
        let kind = match self {
            Self::Clipping => "clipping",
            Self::Saved => "saved",
            Self::Recording => "recording",
            Self::Recorded => "recorded",
        };
        format!("#overlay/{kind}/{}/{}", encode(game), encode(&shortcut))
    }
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            byte => format!("%{byte:02X}"),
        })
        .collect()
}

static APP: OnceLock<(SabineProcessHandle, BridgeEventEmitter)> = OnceLock::new();
static SHOWING: Mutex<Option<WindowId>> = Mutex::new(None);

pub fn launch(process: SabineProcessHandle, events: BridgeEventEmitter) {
    let _ = APP.set((process, events));
}

pub fn show(notice: Notice, game: &str) {
    let page = notice.page(game);
    let Some((process, events)) = APP.get() else {
        return;
    };
    if !sabine::overlays_supported() {
        return;
    }
    thread::spawn(move || {
        if let Some(previous) = SHOWING.lock().expect("overlay lock is poisoned").take() {
            events.close_window(previous);
        }
        let opened = SabineWindow::for_current_app().and_then(|window| {
            process.open_window(
                window
                    .title("Kadar")
                    .fixed_size(400, 96)
                    .overlay(SabineOverlay::new(SabineOverlayAnchor::TopLeft, 0))
                    .content_suffix(page),
            )
        });
        let window = match opened {
            Ok(window) => window,
            Err(error) => return eprintln!("Couldn't show the overlay: {error}"),
        };
        *SHOWING.lock().expect("overlay lock is poisoned") = Some(window);
        thread::sleep(SHOWN);
        let mut showing = SHOWING.lock().expect("overlay lock is poisoned");
        if *showing == Some(window) {
            showing.take();
            events.close_window(window);
        }
    });
}
