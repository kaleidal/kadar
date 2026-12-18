use std::{
    path::PathBuf,
    sync::mpsc::{self, RecvTimeoutError, Sender},
    thread::JoinHandle,
    time::Duration,
};

use anyhow::Result;
use tokio::sync::watch;
use windows::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::{
        Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState},
        WindowsAndMessaging::{GetForegroundWindow, GetWindowRect, IsWindow},
    },
};

use super::{capture::Capture, game::GameCapture};

const CHECK: Duration = Duration::from_secs(1);
const STILL: Duration = Duration::from_secs(5);

pub struct Window {
    game: Option<GameCapture>,
    wake: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Window {
    pub fn start(
        window: isize,
        mut capture: Capture,
        blind: watch::Sender<bool>,
        files: Option<PathBuf>,
        framerate: u32,
    ) -> Result<Self> {
        capture.enable(!exclusive(HWND(window as *mut _)))?;
        let (wake, events) = mpsc::channel();
        let game = files
            .map(|files| {
                GameCapture::start(
                    files,
                    window,
                    capture.pipeline.clone(),
                    capture.clock,
                    framerate,
                    wake.clone(),
                )
            })
            .transpose()?;
        let thread = std::thread::Builder::new()
            .name("kadar-window".into())
            .spawn(move || {
                let window = HWND(window as *mut _);
                while events.recv_timeout(CHECK) != Err(RecvTimeoutError::Disconnected) {
                    if !unsafe { IsWindow(Some(window)) }.as_bool() {
                        return capture.report.finish();
                    }
                    let (hooked, starved) = {
                        let pipeline = capture
                            .pipeline
                            .lock()
                            .expect("capture pipeline is poisoned");
                        (
                            pipeline.hooked(),
                            pipeline.starved(capture.clock.elapsed(), STILL),
                        )
                    };
                    if let Err(error) = capture.enable(!hooked && !exclusive(window)) {
                        return capture.report.fail(error);
                    }
                    blind.send_if_modified(|blind| {
                        let now = starved && fullscreen(window);
                        std::mem::replace(blind, now) != now
                    });
                }
            })?;
        Ok(Self {
            game,
            wake: Some(wake),
            thread: Some(thread),
        })
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.game = None;
        self.wake = None;
        if let Some(thread) = self.thread.take() {
            thread.join().expect("window capture panicked");
        }
    }
}

fn exclusive(window: HWND) -> bool {
    fullscreen(window)
        && unsafe { SHQueryUserNotificationState() }
            .is_ok_and(|state| state == QUNS_RUNNING_D3D_FULL_SCREEN)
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
