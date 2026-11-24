#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod clipper;
mod desktop;
mod games;
mod library;
mod overlay;
mod settings;

use sabine::prelude::*;

fn main() {
    let background = std::env::args().any(|argument| argument == desktop::BACKGROUND);
    SabineWindow::main_with_process(
        |window| {
            let window = desktop::integrate(window.app().background())?
                .title("Kadar")
                .size(1440, 900)
                .min_size(960, 600)
                .transparent(true)
                .app_chrome(AppChrome {
                    sidebar: 0,
                    control_width: 34,
                    ..AppChrome::default()
                })
                .bridge_typed("library.list", library::list)
                .bridge_typed("library.rename", library::rename)
                .bridge_typed("library.remove", library::remove)
                .bridge_typed("library.setTrim", library::set_trim)
                .bridge_typed_async("library.export", library::export::export)
                .bridge_typed("library.cancelExport", library::export::cancel)
                .bridge_typed_async("clipper.state", clipper::state)
                .bridge_typed_async("clipper.save", clipper::save)
                .bridge_typed_async("clipper.setPaused", clipper::set_paused)
                .bridge_typed_async("clipper.retry", clipper::retry)
                .bridge_typed("settings.get", clipper::settings)
                .bridge_typed_async("settings.set", clipper::configure)
                .bridge_event(&clipper::STATE)
                .bridge_event(&clipper::SAVED)
                .bridge_event(&library::export::PROGRESS);
            Ok(window)
        },
        |process| {
            overlay::launch(process.handle(), process.bridge_event_emitter());
            library::export::launch(process.bridge_event_emitter());
            clipper::launch(process.bridge_event_emitter());
            if !background {
                process.handle().present(None);
            }
        },
    );
}
