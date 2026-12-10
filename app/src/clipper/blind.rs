use kadar_recorder::Recorder;

use super::clipper;

/// Tells the clipper whenever the game fills the screen but Kadar can't see
/// it, as with exclusive fullscreen games it may not hook into.
pub fn watch(recorder: &Recorder, generation: u64) {
    let mut blind = recorder.blind();
    sabine::async_runtime().spawn(async move {
        while blind.changed().await.is_ok() {
            let now = *blind.borrow_and_update();
            clipper().blind(generation, now).await;
        }
    });
}
