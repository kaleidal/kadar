use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicBool, Ordering},
};

use sabine::{
    AutostartEntry, BridgeEvent, BridgeEventEmitter, GlobalShortcutActivation,
    GlobalShortcutFailure, GlobalShortcutRegistration, PlatformEvent, Shortcut, ShortcutModifiers,
    SingleInstancePolicy, TrayActivation, TrayHandle, TrayMenuItem, prelude::*, resource_path,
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
const MARK: &str = "mark";
const UPDATE: &str = "update";

pub const SHORTCUT: BridgeEvent<SaveShortcut> = BridgeEvent::new("desktop.shortcut");

static TRAY: OnceLock<TrayHandle> = OnceLock::new();
static EVENTS: OnceLock<BridgeEventEmitter> = OnceLock::new();
static SAVE_UNBOUND: AtomicBool = AtomicBool::new(false);
static RECORD_UNBOUND: AtomicBool = AtomicBool::new(false);
static MARK_UNBOUND: AtomicBool = AtomicBool::new(false);

pub fn launch(tray: Option<TrayHandle>, events: BridgeEventEmitter) {
    if let Some(tray) = tray {
        let _ = TRAY.set(tray);
    }
    let _ = EVENTS.set(events);
}

#[derive(Clone, Copy)]
struct TrayState {
    paused: bool,
    recording: bool,
    update_ready: bool,
}

static TRAY_STATE: Mutex<TrayState> = Mutex::new(TrayState {
    paused: false,
    recording: false,
    update_ready: false,
});

pub fn update_tray(paused: bool, recording: bool) {
    change_tray(|state| {
        state.paused = paused;
        state.recording = recording;
    });
}

pub fn offer_update(ready: bool) {
    change_tray(|state| state.update_ready = ready);
}

fn change_tray(edit: impl FnOnce(&mut TrayState)) {
    let mut state = TRAY_STATE.lock().expect("tray lock is poisoned");
    edit(&mut state);
    if let Some(tray) = TRAY.get() {
        tray.set_menu(menu(*state));
    }
}

fn menu(state: TrayState) -> Vec<TrayMenuItem> {
    let mut items = vec![
        TrayMenuItem::new("open", "Open Kadar"),
        TrayMenuItem::new(SAVE_CLIP, "Save clip"),
        TrayMenuItem::new(
            RECORD,
            if state.recording {
                "Stop recording"
            } else {
                "Start recording"
            },
        ),
        TrayMenuItem::checkbox("pause", "Pause clipping", state.paused),
        TrayMenuItem::separator(),
    ];
    if state.update_ready && !state.recording {
        items.push(TrayMenuItem::new(UPDATE, "Restart to update"));
    }
    items.push(TrayMenuItem::new("quit", "Quit"));
    items
}

static REGISTERED: OnceLock<Hotkey> = OnceLock::new();
static RECORD_REGISTERED: OnceLock<Hotkey> = OnceLock::new();
static MARK_REGISTERED: OnceLock<Hotkey> = OnceLock::new();

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveShortcut {
    registered: Hotkey,
    bound: bool,
    record: Hotkey,
    record_bound: bool,
    mark: Hotkey,
    mark_bound: bool,
    desktop_managed: bool,
}

pub fn registered() -> &'static Hotkey {
    REGISTERED
        .get()
        .expect("the shortcut registers with the window")
}

pub fn record_registered() -> &'static Hotkey {
    RECORD_REGISTERED
        .get()
        .expect("the shortcut registers with the window")
}

pub fn save_bound() -> bool {
    !SAVE_UNBOUND.load(Ordering::Relaxed)
}

pub fn save_shortcut(_: clipper::Request) -> Result<SaveShortcut, BridgeError> {
    Ok(current_save_shortcut())
}

fn current_save_shortcut() -> SaveShortcut {
    SaveShortcut {
        registered: registered().clone(),
        bound: save_bound(),
        record: record_registered().clone(),
        record_bound: !RECORD_UNBOUND.load(Ordering::Relaxed),
        mark: MARK_REGISTERED
            .get()
            .expect("the shortcut registers with the window")
            .clone(),
        mark_bound: !MARK_UNBOUND.load(Ordering::Relaxed),
        desktop_managed: cfg!(target_os = "linux"),
    }
}

fn unbound(flag: &AtomicBool) {
    flag.store(true, Ordering::Relaxed);
    if let Some(events) = EVENTS.get() {
        events.send(&SHORTCUT, &current_save_shortcut());
    }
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
    let mut tray = TrayIcon::new("kadar", "Kadar")
        .menu(menu(*TRAY_STATE.lock().expect("tray lock is poisoned")));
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
            shortcut: shortcut(
                RECORD_REGISTERED.get_or_init(|| settings::current().record_shortcut),
            ),
            action: RECORD.into(),
            description: Some("Start or stop recording".into()),
        })
        .global_shortcut(GlobalShortcutRegistration {
            id: MARK.into(),
            shortcut: shortcut(MARK_REGISTERED.get_or_init(|| settings::current().mark_shortcut)),
            action: MARK.into(),
            description: Some("Mark a moment while recording".into()),
        })
        .on_desktop_event(|app, event| match event {
            PlatformEvent::GlobalShortcut(GlobalShortcutActivation { action, .. }) => {
                match action.as_str() {
                    SAVE_CLIP => clipper::save_in_background(),
                    RECORD => clipper::record_in_background(),
                    MARK => clipper::mark_in_background(),
                    _ => {}
                }
            }
            PlatformEvent::GlobalShortcutFailed(GlobalShortcutFailure { action, .. }) => {
                match action.as_str() {
                    SAVE_CLIP => unbound(&SAVE_UNBOUND),
                    RECORD => unbound(&RECORD_UNBOUND),
                    MARK => unbound(&MARK_UNBOUND),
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
                UPDATE => {
                    if let Err(error) = app.install_update() {
                        eprintln!("Couldn't install the update: {error}");
                    }
                }
                "quit" => {
                    app.quit();
                }
                _ => {}
            },
            _ => {}
        }))
}
