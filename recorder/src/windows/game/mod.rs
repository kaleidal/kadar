mod frames;
mod hook;
mod offsets;
mod protocol;
mod shared;

use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use anyhow::{Result, bail};
use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::IsWindow};

use super::{
    clock::Clock,
    pipeline::{Drawn, Pipeline},
};
use frames::Frames;
use hook::Hook;

const RETRY: Duration = Duration::from_secs(2);
const LOADING: Duration = Duration::from_secs(15);

/// Captures the game from inside it through OBS's graphics hook, which sees
/// exclusive fullscreen games that window capture can't.
pub struct GameCapture {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

enum State {
    Waiting(Instant),
    Hooking(Hook, Instant),
    Capturing(Hook, Frames),
}

enum Ready {
    Pending,
    Opened(Frames),
    Lost,
}

struct Game {
    files: PathBuf,
    window: HWND,
    interval: Duration,
    pipeline: Arc<Mutex<Pipeline>>,
    clock: Clock,
    memory: bool,
    wake: Sender<()>,
}

unsafe impl Send for Game {}

impl GameCapture {
    pub fn start(
        files: PathBuf,
        window: isize,
        pipeline: Arc<Mutex<Pipeline>>,
        clock: Clock,
        framerate: u32,
        wake: Sender<()>,
    ) -> Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let game = Game {
            files,
            window: HWND(window as *mut _),
            interval: Duration::from_secs(1) / framerate,
            pipeline,
            clock,
            memory: false,
            wake,
        };
        let thread = thread::Builder::new().name("kadar-game".into()).spawn({
            let stop = stop.clone();
            move || game.run(&stop)
        })?;
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for GameCapture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.join().expect("the game capture panicked");
        }
    }
}

impl Game {
    fn run(mut self, stop: &AtomicBool) {
        let mut state = State::Waiting(Instant::now());
        let mut deadline = Instant::now();
        while !stop.load(Ordering::Relaxed) {
            deadline = (deadline + self.interval).max(Instant::now());
            thread::sleep(deadline.saturating_duration_since(Instant::now()));
            let capturing = matches!(state, State::Capturing(..));
            state = match self.advance(state) {
                Ok(next) => next,
                Err(error) => {
                    eprintln!("Game capture stopped, using window capture: {error:#}");
                    self.set_hooked(&mut self.pipeline(), false);
                    return;
                }
            };
            if capturing && !matches!(state, State::Capturing(..)) {
                self.set_hooked(&mut self.pipeline(), false);
            }
        }
    }

    fn set_hooked(&self, pipeline: &mut Pipeline, hooked: bool) {
        if pipeline.hooked() != hooked {
            pipeline.set_hooked(hooked);
            let _ = self.wake.send(());
        }
    }

    fn advance(&mut self, state: State) -> Result<State> {
        Ok(match state {
            State::Waiting(at) if Instant::now() >= at => {
                State::Hooking(Hook::inject(&self.files, self.window)?, Instant::now())
            }
            State::Hooking(hook, _) | State::Capturing(hook, _) if self.ended(&hook) => {
                State::Waiting(Instant::now() + RETRY)
            }
            State::Hooking(mut hook, since) => {
                if !hook.attach(&self.files, self.interval, self.memory)? {
                    if since.elapsed() > LOADING {
                        bail!("OBS's graphics hook never loaded in the game");
                    }
                    return Ok(State::Hooking(hook, since));
                }
                match self.frames(&hook)? {
                    Ready::Pending => State::Hooking(hook, since),
                    Ready::Opened(frames) => self.capture(hook, frames)?,
                    Ready::Lost => State::Waiting(Instant::now() + RETRY),
                }
            }
            State::Capturing(hook, frames) => match self.frames(&hook)? {
                Ready::Pending => self.capture(hook, frames)?,
                Ready::Opened(frames) => self.capture(hook, frames)?,
                Ready::Lost => State::Waiting(Instant::now() + RETRY),
            },
            state => state,
        })
    }

    fn ended(&self, hook: &Hook) -> bool {
        hook.ended() || !unsafe { IsWindow(Some(self.window)) }.as_bool()
    }

    /// Opens the frames the hook shares once it's ready, and falls back to
    /// shared memory when this GPU can't open the game's texture, as when the
    /// game runs on another GPU.
    fn frames(&mut self, hook: &Hook) -> Result<Ready> {
        let Some(info) = hook.ready() else {
            return Ok(Ready::Pending);
        };
        if info.major > protocol::HOOK_MAJOR {
            bail!(
                "OBS's graphics hook is version {}.{}",
                info.major,
                info.minor
            );
        }
        let opened = Frames::open(&info, self.window, self.pipeline().device());
        match opened {
            Ok(Some(frames)) => Ok(Ready::Opened(frames)),
            Ok(None) => Ok(Ready::Lost),
            Err(error) if info.kind != protocol::CAPTURE_MEMORY && !self.memory => {
                eprintln!("Sharing the game's frames through memory: {error:#}");
                self.memory = true;
                Ok(Ready::Lost)
            }
            Err(error) => Err(error),
        }
    }

    fn capture(&self, hook: Hook, frames: Frames) -> Result<State> {
        let mut pipeline = self.pipeline();
        let mutexes = hook.mutexes().expect("a capturing hook is attached");
        if frames.update(pipeline.context(), mutexes)? {
            let drawn = Drawn {
                view: &frames.view,
                size: frames.size,
                flip: frames.flip,
                linear: frames.linear,
            };
            pipeline.game_frame(drawn, self.clock.elapsed())?;
            self.set_hooked(&mut pipeline, true);
        }
        drop(pipeline);
        Ok(State::Capturing(hook, frames))
    }

    fn pipeline(&self) -> std::sync::MutexGuard<'_, Pipeline> {
        self.pipeline.lock().expect("capture pipeline is poisoned")
    }
}
