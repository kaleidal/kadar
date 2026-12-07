use std::{
    sync::{Mutex, OnceLock},
    thread,
    time::Duration,
};

use sabine::{
    BridgeEventEmitter, SabineOverlay, SabineOverlayAnchor, SabineProcessHandle,
    WindowBackgroundEffect, WindowId, WindowRegion, prelude::*,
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
        let record =
            serde_json::to_string(desktop::record_registered()).expect("shortcuts serialize");
        let kind = match self {
            Self::Clipping => "clipping",
            Self::Saved => "saved",
            Self::Recording => "recording",
            Self::Recorded => "recorded",
        };
        format!(
            "#overlay/{kind}/{}/{}/{}",
            encode(game),
            encode(&shortcut),
            encode(&record)
        )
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

/// Where the overlay page draws its notice, in logical pixels.
const NOTICE_TOP: u32 = 28;
const NOTICE_WIDTH: u32 = 340;
const NOTICE_HEIGHT: u32 = 64;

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
                    .fixed_size(NOTICE_WIDTH, NOTICE_TOP + NOTICE_HEIGHT)
                    .overlay(SabineOverlay::new(SabineOverlayAnchor::TopLeft, 0))
                    .frameless()
                    .background_effect(WindowBackgroundEffect::None)
                    // Windows draws a border and shadow around a window and
                    // rounds its corners. Shaping the window to the notice
                    // leaves none of that, and nothing around the notice.
                    .input_region(WindowRegion::rect(
                        0,
                        NOTICE_TOP as i32,
                        NOTICE_WIDTH as i32,
                        NOTICE_HEIGHT as i32,
                    ))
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
