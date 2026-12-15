#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod appearance;
mod clipper;
mod cloud;
mod desktop;
mod games;
mod library;
mod overlay;
mod settings;
mod updates;

use sabine::prelude::*;

fn main() {
    let background = std::env::args().any(|argument| argument == desktop::BACKGROUND);
    SabineWindow::main_with_process(
        |window| {
            let window = desktop::integrate(window.app().background())?
                .title("Kadar")
                .size(1600, 1000)
                .screen_share(0.82, 0.86)
                .min_size(1100, 700)
                .transparent(true)
                .app_chrome(AppChrome {
                    titlebar: 60,
                    sidebar: 0,
                    control_width: 46,
                    ..AppChrome::default()
                })
                .bridge_typed("library.list", library::list)
                .bridge_typed("library.rename", library::rename)
                .bridge_typed("library.remove", library::remove)
                .bridge_typed("library.offload", library::offload)
                .bridge_typed("library.setEdit", library::set_edit)
                .bridge_typed_async("library.storage", library::storage)
                .bridge_typed_async("library.filmstrip", library::preview::filmstrip)
                .bridge_typed_async("library.scrubber", library::preview::scrubber)
                .bridge_typed_async("library.waveforms", library::preview::waveforms)
                .bridge_typed_async("library.thumbnail", library::preview::thumbnail)
                .bridge_typed_async("library.export", library::export::export)
                .bridge_typed("library.cancelExport", library::export::cancel)
                .bridge_typed_async("library.medalPreflight", library::medal::preflight)
                .bridge_typed("library.importMedal", library::medal::import)
                .bridge_typed("library.cancelMedalImport", library::medal::cancel)
                .bridge_typed_async("clipper.state", clipper::state)
                .bridge_typed_async("clipper.save", clipper::save)
                .bridge_typed_async("clipper.setPaused", clipper::set_paused)
                .bridge_typed_async("clipper.retry", clipper::retry)
                .bridge_typed_async("clipper.windows", clipper::windows)
                .bridge_typed_async("clipper.choose", clipper::choose)
                .bridge_typed_async("clipper.startRecording", clipper::start_recording)
                .bridge_typed_async("clipper.stopRecording", clipper::stop_recording)
                .bridge_typed_async("clipper.mark", clipper::mark)
                .bridge_typed("settings.get", clipper::settings)
                .bridge_typed("app.version", updates::version)
                .bridge_typed_async("settings.set", clipper::configure)
                .bridge_typed_async("cloud.account", cloud::account)
                .bridge_typed_async("cloud.signIn", cloud::sign_in)
                .bridge_typed_async("cloud.signUp", cloud::sign_up)
                .bridge_typed_async("cloud.discord", cloud::discord)
                .bridge_typed_async("cloud.signOut", cloud::sign_out)
                .bridge_typed_async("cloud.deleteAccount", cloud::delete_account)
                .bridge_typed_async("cloud.upgrade", cloud::upgrade)
                .bridge_typed_async("cloud.share", cloud::share)
                .bridge_typed_async("cloud.clips", cloud::clips)
                .bridge_typed_async("cloud.keep", cloud::keep)
                .bridge_typed_async("cloud.rename", cloud::rename)
                .bridge_typed_async("cloud.remove", cloud::remove)
                .bridge_typed("settings.saveShortcut", desktop::save_shortcut)
                .bridge_typed_async("appearance.luft", appearance::luft)
                .bridge_event(&appearance::LUFT)
                .bridge_event(&clipper::STATE)
                .bridge_event(&clipper::SAVED)
                .bridge_event(&cloud::UPLOAD)
                .bridge_event(&cloud::DISCORD)
                .bridge_event(&library::PRUNED)
                .bridge_event(&desktop::SHORTCUT)
                .bridge_event(&library::export::PROGRESS)
                .bridge_event(&library::medal::PROGRESS)
                .bridge_event(&library::medal::FINISHED);
            Ok(window)
        },
        |process| {
            appearance::launch(process.bridge_event_emitter());
            overlay::launch(process.handle(), process.bridge_event_emitter());
            desktop::launch(process.tray(), process.bridge_event_emitter());
            updates::launch(&process.handle());
            library::export::launch(process.bridge_event_emitter());
            library::medal::launch(process.bridge_event_emitter());
            clipper::launch(process.bridge_event_emitter());
            cloud::launch(process.bridge_event_emitter());
            if !background {
                process.handle().present(None);
            }
        },
    );
}
