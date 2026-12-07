use std::collections::HashMap;

use windows::Win32::{
    Foundation::{CloseHandle, HWND},
    System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    },
    UI::WindowsAndMessaging::GetWindowThreadProcessId,
};

const DISCORD: [&str; 3] = ["discord.exe", "discordptb.exe", "discordcanary.exe"];

/// The process that owns a window.
pub fn owner(window: isize) -> Option<u32> {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(HWND(window as _), Some(&mut process)) };
    (process != 0).then_some(process)
}

/// Discord's first process. Its voice plays from a process it started, so
/// recording the first one's tree catches it.
pub fn discord() -> Option<u32> {
    let processes = running();
    processes
        .iter()
        .filter(|(_, (name, _))| DISCORD.contains(&name.as_str()))
        .find(|(_, (name, parent))| {
            processes
                .get(parent)
                .is_none_or(|(parent_name, _)| parent_name != name)
        })
        .map(|(&process, _)| process)
}

/// Every running process, by id, with its lowercase image name and parent.
pub fn running() -> HashMap<u32, (String, u32)> {
    let mut processes = HashMap::new();
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return processes;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
    while more {
        let length = entry
            .szExeFile
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(entry.szExeFile.len());
        let name = String::from_utf16_lossy(&entry.szExeFile[..length]).to_lowercase();
        processes.insert(entry.th32ProcessID, (name, entry.th32ParentProcessID));
        more = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
    }
    unsafe {
        let _ = CloseHandle(snapshot);
    }
    processes
}
