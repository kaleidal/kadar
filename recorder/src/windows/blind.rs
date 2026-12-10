use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, RecvTimeoutError, Sender},
    },
    thread::JoinHandle,
    time::Duration,
};

use anyhow::Result;
use tokio::sync::watch;
use windows::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect},
};

use super::{clock::Clock, pipeline::Pipeline};

const CHECK: Duration = Duration::from_secs(1);
const STILL: Duration = Duration::from_secs(5);

/// Notices when the game fills the screen in front of everything yet capture
/// gets no frames from it, as with exclusive fullscreen games Kadar can't
/// hook into.
pub struct Blind {
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Blind {
    pub fn start(
        window: isize,
        pipeline: Arc<Mutex<Pipeline>>,
        clock: Clock,
        blind: watch::Sender<bool>,
    ) -> Result<Self> {
        let (stop, stopped) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("kadar-blind".into())
            .spawn(move || {
                let window = HWND(window as *mut _);
                while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(CHECK) {
                    let starved = pipeline
                        .lock()
                        .expect("capture pipeline is poisoned")
                        .starved(clock.elapsed(), STILL);
                    blind.send_if_modified(|blind| {
                        let now = starved && fullscreen(window);
                        std::mem::replace(blind, now) != now
                    });
                }
            })?;
        Ok(Self {
            stop: Some(stop),
            thread: Some(thread),
        })
    }
}

impl Drop for Blind {
    fn drop(&mut self) {
        self.stop = None;
        if let Some(thread) = self.thread.take() {
            thread.join().expect("the blind watcher panicked");
        }
    }
}

fn fullscreen(window: HWND) -> bool {
    if unsafe { GetForegroundWindow() } != window {
        return false;
    }
    let mut bounds = RECT::default();
    let mut monitor = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetWindowRect(window, &mut bounds) }.is_ok()
        && unsafe {
            GetMonitorInfoW(
                MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
                &mut monitor,
            )
        }
        .as_bool()
        && bounds.left <= monitor.rcMonitor.left
        && bounds.top <= monitor.rcMonitor.top
        && bounds.right >= monitor.rcMonitor.right
        && bounds.bottom >= monitor.rcMonitor.bottom
}
