use sabine::{
    AutostartEntry, GlobalShortcutActivation, GlobalShortcutRegistration, PlatformEvent, Shortcut,
    SingleInstancePolicy, TrayActivation, TrayMenuItem, prelude::*, resource_path,
};

use crate::{clipper, settings};

pub const BACKGROUND: &str = "--background";
const SAVE_CLIP: &str = "save-clip";

pub fn integrate(window: SabineWindow) -> SabineResult<SabineWindow> {
    let executable = std::env::current_exe().map_err(|error| SabineError::CreationFailed {
        message: error.to_string(),
    })?;
    let mut tray = TrayIcon::new("kadar", "Kadar").menu(vec![
        TrayMenuItem::new("open", "Open Kadar"),
        TrayMenuItem::new(SAVE_CLIP, "Save clip"),
        TrayMenuItem::checkbox("pause", "Pause clipping", false),
        TrayMenuItem::separator(),
        TrayMenuItem::new("quit", "Quit"),
    ]);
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
            shortcut: Shortcut::new("F8"),
            action: SAVE_CLIP.into(),
            description: Some("Save a clip".into()),
        })
        .on_desktop_event(|app, event| match event {
            PlatformEvent::GlobalShortcut(GlobalShortcutActivation { action, .. })
                if action == SAVE_CLIP =>
            {
                clipper::save_in_background()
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
                "pause" => clipper::pause_in_background(checked.unwrap_or(false)),
                "quit" => {
                    app.quit();
                }
                _ => {}
            },
            _ => {}
        }))
}
