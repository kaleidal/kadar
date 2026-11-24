use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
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

use super::steam;

#[derive(Default)]
pub struct Processes {
    images: HashMap<u32, Option<PathBuf>>,
}

impl Processes {
    pub fn steam_games(&mut self) -> BTreeMap<u32, u32> {
        let Some(app) = running_app() else {
            return BTreeMap::new();
        };
        let Some(folder) = steam::install_folder(app).and_then(|folder| comparable(&folder)) else {
            return BTreeMap::new();
        };
        let alive = processes();
        self.images.retain(|pid, _| alive.contains(pid));
        let pids: Vec<u32> = alive
            .into_iter()
            .filter(|pid| {
                self.images
                    .entry(*pid)
                    .or_insert_with(|| image(*pid).and_then(|path| comparable(&path)))
                    .as_ref()
                    .is_some_and(|path| path.starts_with(&folder))
            })
            .collect();
        pids.iter()
            .copied()
            .find(|pid| window(*pid).is_some())
            .or_else(|| pids.first().copied())
            .map(|pid| BTreeMap::from([(app, pid)]))
            .unwrap_or_default()
    }
}

pub fn executable(pid: u32) -> Option<String> {
    Some(image(pid)?.file_stem()?.to_string_lossy().into_owned())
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

fn processes() -> Vec<u32> {
    let mut pids = Vec::new();
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return pids;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
    while more {
        pids.push(entry.th32ProcessID);
        more = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
    }
    unsafe {
        let _ = CloseHandle(snapshot);
    }
    pids
}

fn image(pid: u32) -> Option<PathBuf> {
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
