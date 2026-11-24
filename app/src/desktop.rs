use std::sync::OnceLock;

use sabine::{
    AutostartEntry, GlobalShortcutActivation, GlobalShortcutRegistration, PlatformEvent, Shortcut,
    ShortcutModifiers, SingleInstancePolicy, TrayActivation, TrayHandle, TrayMenuItem, prelude::*,
    resource_path,
};
use serde::Serialize;
use specta::Type;

use crate::{
    clipper,
    settings::{self, Hotkey},
};

pub const BACKGROUND: &str = "--background";
const SAVE_CLIP: &str = "save-clip";
const RECORD: &str = "record";

static TRAY: OnceLock<TrayHandle> = OnceLock::new();

pub fn launch(tray: Option<TrayHandle>) {
    if let Some(tray) = tray {
        let _ = TRAY.set(tray);
    }
}

pub fn update_tray(paused: bool, recording: bool) {
    if let Some(tray) = TRAY.get() {
        tray.set_menu(menu(paused, recording));
    }
}

fn menu(paused: bool, recording: bool) -> Vec<TrayMenuItem> {
    vec![
        TrayMenuItem::new("open", "Open Kadar"),
        TrayMenuItem::new(SAVE_CLIP, "Save clip"),
        TrayMenuItem::new(
            RECORD,
            if recording {
                "Stop recording"
            } else {
                "Start recording"
            },
        ),
        TrayMenuItem::checkbox("pause", "Pause clipping", paused),
        TrayMenuItem::separator(),
        TrayMenuItem::new("quit", "Quit"),
    ]
}

static REGISTERED: OnceLock<Hotkey> = OnceLock::new();

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveShortcut {
    registered: Hotkey,
    desktop_managed: bool,
}

pub fn registered() -> &'static Hotkey {
    REGISTERED
        .get()
        .expect("the shortcut registers with the window")
}

pub fn save_shortcut(_: clipper::Request) -> Result<SaveShortcut, BridgeError> {
    Ok(SaveShortcut {
        registered: registered().clone(),
        desktop_managed: cfg!(target_os = "linux"),
    })
}

fn shortcut(hotkey: &Hotkey) -> Shortcut {
    Shortcut {
        modifiers: ShortcutModifiers {
            ctrl: hotkey.ctrl,
            alt: hotkey.alt,
            shift: hotkey.shift,
            meta: hotkey.meta,
        },
        key: hotkey.key.clone(),
    }
}

pub fn integrate(window: SabineWindow) -> SabineResult<SabineWindow> {
    let executable = std::env::current_exe().map_err(|error| SabineError::CreationFailed {
        message: error.to_string(),
    })?;
    let mut tray = TrayIcon::new("kadar", "Kadar").menu(menu(false, false));
    if let Some(icon) = resource_path("tray-icon") {
        tray = tray.icon(icon);
    }
    Ok(window
        .tray_icon(tray)
        .single_instance(SingleInstancePolicy::FocusExisting)
        .autostart(AutostartEntry {
            id: settings::APP_ID.into(),
            name: "Kadar".into(),
            command: format!("\"{}\" {BACKGROUND}", executable.display()),
            enabled: settings::current().start_at_login,
        })
        .global_shortcut(GlobalShortcutRegistration {
            id: SAVE_CLIP.into(),
            shortcut: shortcut(REGISTERED.get_or_init(|| settings::current().save_shortcut)),
            action: SAVE_CLIP.into(),
            description: Some("Save a clip".into()),
        })
        .global_shortcut(GlobalShortcutRegistration {
            id: RECORD.into(),
            shortcut: Shortcut::new("F9"),
            action: RECORD.into(),
            description: Some("Start or stop recording".into()),
        })
        .on_desktop_event(|app, event| match event {
            PlatformEvent::GlobalShortcut(GlobalShortcutActivation { action, .. }) => {
                match action.as_str() {
                    SAVE_CLIP => clipper::save_in_background(),
                    RECORD => clipper::record_in_background(),
                    _ => {}
                }
            }
            PlatformEvent::Tray(TrayActivation { item_id: None, .. }) => {
                app.present(None);
            }
            PlatformEvent::Tray(TrayActivation {
                item_id: Some(item),
                checked,
                ..
            }) => match item.as_str() {
                "open" => {
                    app.present(None);
                }
                SAVE_CLIP => clipper::save_in_background(),
                RECORD => clipper::record_in_background(),
                "pause" => clipper::pause_in_background(checked.unwrap_or(false)),
                "quit" => {
                    app.quit();
                }
                _ => {}
            },
            _ => {}
        }))
}
