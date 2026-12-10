use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, RECT},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            Threading::{
                OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                QueryFullProcessImageNameW,
            },
        },
        UI::WindowsAndMessaging::{
            EnumWindows, GW_OWNER, GetClientRect, GetWindow, GetWindowThreadProcessId,
            IsWindowVisible,
        },
    },
    core::{BOOL, PWSTR},
};

use super::{Launch, installed, steam};

const REFRESH: Duration = Duration::from_secs(30);

struct Install {
    folder: PathBuf,
    launch: Launch,
}

#[derive(Default)]
pub struct Processes {
    images: HashMap<u32, Option<PathBuf>>,
    installs: Vec<Install>,
    refreshed: Option<Instant>,
}

impl Processes {
    pub fn running(&mut self) -> BTreeMap<Launch, u32> {
        if self
            .refreshed
            .is_none_or(|refreshed| refreshed.elapsed() > REFRESH)
        {
            self.installs = installed::games()
                .into_iter()
                .filter_map(|(folder, game)| {
                    Some(Install {
                        folder: comparable(&folder)?,
                        launch: Launch::Named(game),
                    })
                })
                .collect();
            self.refreshed = Some(Instant::now());
        }
        let steam = running_app().and_then(|app| {
            Some(Install {
                folder: comparable(&steam::install_folder(app)?)?,
                launch: Launch::Steam(app),
            })
        });
        let installs: Vec<&Install> = steam.iter().chain(&self.installs).collect();
        if installs.is_empty() {
            return BTreeMap::new();
        }
        let alive = processes();
        self.images.retain(|pid, _| alive.contains(pid));
        let mut found: BTreeMap<Launch, Vec<u32>> = BTreeMap::new();
        for pid in alive {
            let Some(image) = self
                .images
                .entry(pid)
                .or_insert_with(|| image(pid).and_then(|path| comparable(&path)))
            else {
                continue;
            };
            if let Some(install) = installs
                .iter()
                .filter(|install| image.starts_with(&install.folder))
                .max_by_key(|install| install.folder.as_os_str().len())
            {
                found.entry(install.launch.clone()).or_default().push(pid);
            }
        }
        found
            .into_iter()
            .map(|(launch, pids)| {
                let pid = pids
                    .iter()
                    .copied()
                    .find(|pid| window(*pid).is_some())
                    .unwrap_or(pids[0]);
                (launch, pid)
            })
            .collect()
    }
}

pub fn executable(pid: u32) -> Option<String> {
    Some(image(pid)?.file_stem()?.to_string_lossy().into_owned())
}

pub fn program(pid: u32) -> Option<String> {
    Some(image(pid)?.file_name()?.to_string_lossy().into_owned())
}

pub fn window(pid: u32) -> Option<isize> {
    let mut search = Search { pid, best: None };
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM((&raw mut search) as isize));
    }
    search.best.map(|(window, _)| window.0 as isize)
}

struct Search {
    pid: u32,
    best: Option<(HWND, i64)>,
}

unsafe extern "system" fn visit(window: HWND, search: LPARAM) -> BOOL {
    let search = unsafe { &mut *(search.0 as *mut Search) };
    let mut owner = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut owner)) };
    if owner != search.pid
        || !unsafe { IsWindowVisible(window) }.as_bool()
        || unsafe { GetWindow(window, GW_OWNER) }.is_ok_and(|owner| !owner.is_invalid())
    {
        return true.into();
    }
    let mut client = RECT::default();
    if unsafe { GetClientRect(window, &mut client) }.is_ok() {
        let area = i64::from(client.right - client.left) * i64::from(client.bottom - client.top);
        if area > 0 && search.best.is_none_or(|(_, best)| area > best) {
            search.best = Some((window, area));
        }
    }
    true.into()
}

fn running_app() -> Option<u32> {
    windows_registry::CURRENT_USER
        .open(r"Software\Valve\Steam")
        .and_then(|key| key.get_u32("RunningAppID"))
        .ok()
        .filter(|app| *app != 0)
}

fn processes() -> HashSet<u32> {
    let mut pids = HashSet::new();
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return pids;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
    while more {
        pids.insert(entry.th32ProcessID);
        more = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
    }
    unsafe {
        let _ = CloseHandle(snapshot);
    }
    pids
}

pub fn image(pid: u32) -> Option<PathBuf> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    let queried = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        )
    };
    unsafe {
        let _ = CloseHandle(process);
    }
    queried.ok()?;
    Some(PathBuf::from(String::from_utf16_lossy(
        &path[..length as usize],
    )))
}

fn comparable(path: &Path) -> Option<PathBuf> {
    let canonical = path.canonicalize().ok()?;
    Some(PathBuf::from(canonical.to_string_lossy().to_lowercase()))
}
