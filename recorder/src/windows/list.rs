use std::path::Path;

use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, RECT},
        Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
        System::Threading::{
            GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
        },
        UI::WindowsAndMessaging::{
            EnumWindows, GW_OWNER, GWL_EXSTYLE, GetClientRect, GetWindow, GetWindowLongW,
            GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
        },
    },
    core::{BOOL, PWSTR},
};

use crate::OpenWindow;

/// Visible top-level windows of other programs, in Z order.
pub fn windows() -> Vec<OpenWindow> {
    let mut found = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM((&raw mut found) as isize));
    }
    found
}

unsafe extern "system" fn visit(window: HWND, found: LPARAM) -> BOOL {
    let found = unsafe { &mut *(found.0 as *mut Vec<OpenWindow>) };
    if let Some(open) = describe(window) {
        found.push(open);
    }
    true.into()
}

fn describe(window: HWND) -> Option<OpenWindow> {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    let shown = unsafe { IsWindowVisible(window) }.as_bool()
        && !unsafe { GetWindow(window, GW_OWNER) }.is_ok_and(|owner| !owner.is_invalid())
        && unsafe { GetWindowLongW(window, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0 == 0
        && !cloaked(window)
        && has_area(window);
    if !shown || pid == unsafe { GetCurrentProcessId() } {
        return None;
    }
    let mut title = [0u16; 512];
    let length = unsafe { GetWindowTextW(window, &mut title) };
    let title = String::from_utf16_lossy(&title[..usize::try_from(length).ok()?]);
    if title.trim().is_empty() {
        return None;
    }
    Some(OpenWindow {
        title,
        app_id: program(pid).unwrap_or_default(),
        handle: Some(window.0 as isize),
    })
}

fn cloaked(window: HWND) -> bool {
    let mut cloaked = 0u32;
    unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        )
    }
    .is_ok_and(|()| cloaked != 0)
}

fn has_area(window: HWND) -> bool {
    let mut client = RECT::default();
    unsafe { GetClientRect(window, &mut client) }
        .is_ok_and(|()| client.right > client.left && client.bottom > client.top)
}

fn program(pid: u32) -> Option<String> {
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
    let path = String::from_utf16_lossy(&path[..length as usize]);
    Some(Path::new(&path).file_name()?.to_string_lossy().into_owned())
}
