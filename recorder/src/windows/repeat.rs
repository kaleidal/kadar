use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, RecvTimeoutError, Sender},
    },
    thread::JoinHandle,
    time::Duration,
};

use anyhow::Result;

use super::{Report, clock::Clock, pipeline::Pipeline};

/// Windows only sends a frame when the picture changes, so this fills the
/// gaps with the last one at the recording's framerate.
pub struct Repeater {
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Repeater {
    pub fn start(
        pipeline: Arc<Mutex<Pipeline>>,
        clock: Clock,
        framerate: u32,
        report: Report,
    ) -> Result<Self> {
        let interval = Duration::from_secs(1) / framerate;
        let (stop, stopped) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("kadar-repeat".into())
            .spawn(move || {
                while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(interval) {
                    let repeated = pipeline
                        .lock()
                        .expect("capture pipeline is poisoned")
                        .repeat(clock.elapsed());
                    if let Err(error) = repeated {
                        return report.fail(error);
                    }
                }
            })?;
        Ok(Self {
            stop: Some(stop),
            thread: Some(thread),
        })
    }
}

impl Drop for Repeater {
    fn drop(&mut self) {
        self.stop = None;
        if let Some(thread) = self.thread.take() {
            thread.join().expect("the frame repeater panicked");
        }
    }
}
