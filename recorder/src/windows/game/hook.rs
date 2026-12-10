use std::{
    os::windows::process::CommandExt,
    path::Path,
    process::{Child, Command},
    ptr,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND},
        System::Threading::{
            CREATE_NO_WINDOW, CreateMutexW, IsWow64Process, OpenProcess,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, SetEvent,
        },
        UI::WindowsAndMessaging::GetWindowThreadProcessId,
    },
    core::{BOOL, Owned},
};

use super::{
    offsets,
    protocol::{self, HookInfo},
    shared::{self, Mapping},
};

/// OBS's graphics hook loaded in a game, following the handshake of OBS's
/// game capture: inject it, hand it the present offsets, then wait for it
/// to share the game's frames.
pub struct Hook {
    pid: u32,
    wide: bool,
    process: Owned<HANDLE>,
    _keepalive: Owned<HANDLE>,
    injector: Option<Child>,
    attached: Option<Attached>,
}

struct Attached {
    info: Mapping,
    stop: Owned<HANDLE>,
    ready: Owned<HANDLE>,
    _restart: Owned<HANDLE>,
    _exit: Owned<HANDLE>,
    mutexes: [Owned<HANDLE>; 2],
}

unsafe impl Send for Hook {}

impl Hook {
    pub fn inject(files: &Path, window: HWND) -> Result<Self> {
        let mut pid = 0;
        let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
        if thread == 0 {
            bail!("the game's window is gone");
        }
        let process = unsafe {
            Owned::new(OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                false,
                pid,
            )?)
        };
        let mut emulated = BOOL::default();
        unsafe { IsWow64Process(*process, &mut emulated) }?;
        let wide = !emulated.as_bool();
        let keepalive = unsafe {
            Owned::new(CreateMutexW(
                None,
                false,
                &protocol::name(protocol::KEEPALIVE, pid),
            )?)
        };
        let injector = match shared::event(&protocol::name(protocol::RESTART, pid))? {
            Some(restart) => {
                unsafe { SetEvent(*restart) }?;
                None
            }
            None => Some(spawn_injector(files, wide, thread)?),
        };
        Ok(Self {
            pid,
            wide,
            process,
            _keepalive: keepalive,
            injector,
            attached: None,
        })
    }

    /// Connects to the hook once it has loaded, telling it where to hook, how
    /// often to share a frame, and whether to share it through memory.
    pub fn attach(&mut self, files: &Path, interval: Duration, memory: bool) -> Result<bool> {
        if self.attached.is_some() {
            return Ok(true);
        }
        if let Some(injector) = &mut self.injector
            && let Some(status) = injector.try_wait()?
        {
            if !status.success() {
                bail!("OBS's inject helper failed with {status}");
            }
            self.injector = None;
        }
        let pid = self.pid;
        let Some(first) = shared::mutex(&protocol::name(protocol::TEXTURE_MUTEXES[0], pid))? else {
            return Ok(false);
        };
        let second = shared::mutex(&protocol::name(protocol::TEXTURE_MUTEXES[1], pid))?
            .context("the hook made only one texture mutex")?;
        let info = Mapping::open(
            &protocol::name(protocol::HOOK_INFO, pid),
            size_of::<HookInfo>(),
        )?
        .context("the hook shares no capture info")?;
        let offsets = offsets::find(files, self.wide)?;
        let hook = info.pointer::<HookInfo>();
        unsafe {
            (*hook).offsets = offsets;
            (*hook).capture_overlay = false;
            (*hook).force_memory = memory;
            (*hook).use_scale = false;
            (*hook).allow_srgb_alias = false;
            (*hook).frame_interval = interval.as_nanos() as u64 / 2;
        }
        let event = |name| {
            shared::event(&protocol::name(name, pid))?
                .with_context(|| format!("the hook made no {name} event"))
        };
        let init = event(protocol::INIT)?;
        self.attached = Some(Attached {
            stop: event(protocol::STOP)?,
            ready: event(protocol::READY)?,
            _restart: event(protocol::RESTART)?,
            _exit: event(protocol::EXIT)?,
            info,
            mutexes: [first, second],
        });
        unsafe { SetEvent(*init) }?;
        Ok(true)
    }

    pub fn ready(&self) -> Option<HookInfo> {
        let attached = self.attached.as_ref()?;
        shared::signalled(*attached.ready)
            .then(|| unsafe { ptr::read_volatile(attached.info.pointer::<HookInfo>()) })
    }

    pub fn ended(&self) -> bool {
        shared::signalled(*self.process)
            || self
                .attached
                .as_ref()
                .is_some_and(|attached| shared::signalled(*attached.stop))
    }

    pub fn mutexes(&self) -> Option<[HANDLE; 2]> {
        let attached = self.attached.as_ref()?;
        Some([*attached.mutexes[0], *attached.mutexes[1]])
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        if let Some(attached) = &self.attached {
            let _ = unsafe { SetEvent(*attached.stop) };
        }
    }
}

fn spawn_injector(files: &Path, wide: bool, thread: u32) -> Result<Child> {
    let helper = files.join(if wide {
        "inject-helper64.exe"
    } else {
        "inject-helper32.exe"
    });
    let hook = files.join(if wide {
        "graphics-hook64.dll"
    } else {
        "graphics-hook32.dll"
    });
    Command::new(&helper)
        .arg(hook)
        .arg("1")
        .arg(thread.to_string())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .with_context(|| format!("couldn't run {}", helper.display()))
}
