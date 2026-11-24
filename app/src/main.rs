#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod library;
mod recorder;

use sabine::prelude::*;

fn main() {
    SabineWindow::main_with_process(
        |window| {
            Ok(window
                .app()
                .title("Kadar")
                .size(1280, 800)
                .min_size(880, 560)
                .transparent(true)
                .app_chrome(AppChrome {
                    sidebar: 0,
                    ..AppChrome::default()
                })
                .bridge_typed("library.list", library::list)
                .bridge_typed("library.rename", library::rename)
                .bridge_typed("library.remove", library::remove)
                .bridge_typed("library.setTrim", library::set_trim)
                .bridge_typed_async("recorder.state", recorder::state)
                .bridge_typed_async("recorder.save", recorder::save)
                .bridge_typed("recorder.start", recorder::start)
                .bridge_event(&recorder::STATE)
                .bridge_event(&recorder::SAVED))
        },
        |process| recorder::watch(process.bridge_event_emitter()),
    );
}
