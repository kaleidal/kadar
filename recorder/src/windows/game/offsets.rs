use std::{os::windows::process::CommandExt, path::Path, process::Command, sync::Mutex};

use anyhow::{Context, Result, bail};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

use super::protocol::Offsets;

static FOUND: Mutex<[Option<Offsets>; 2]> = Mutex::new([None, None]);

/// Where Direct3D's present calls sit in this Windows install, which the hook
/// patches, found once per run by OBS's helper for the game's architecture.
pub fn find(files: &Path, wide: bool) -> Result<Offsets> {
    let mut found = FOUND.lock().expect("graphics offsets are poisoned");
    if let Some(offsets) = found[usize::from(wide)] {
        return Ok(offsets);
    }
    let helper = files.join(if wide {
        "get-graphics-offsets64.exe"
    } else {
        "get-graphics-offsets32.exe"
    });
    let output = Command::new(&helper)
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .with_context(|| format!("couldn't run {}", helper.display()))?;
    if !output.status.success() {
        bail!("{} failed with {}", helper.display(), output.status);
    }
    let offsets = parse(&String::from_utf8_lossy(&output.stdout));
    found[usize::from(wide)] = Some(offsets);
    Ok(offsets)
}

fn parse(text: &str) -> Offsets {
    let mut offsets = Offsets::default();
    let mut section = "";
    for line in text.lines().map(str::trim) {
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|line| line.strip_suffix(']'))
        {
            section = name;
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Ok(value) = u32::from_str_radix(value.trim().trim_start_matches("0x"), 16) else {
            continue;
        };
        let field = match (section, key.trim()) {
            ("d3d8", "present") => &mut offsets.d3d8_present,
            ("d3d9", "present") => &mut offsets.d3d9_present,
            ("d3d9", "present_ex") => &mut offsets.d3d9_present_ex,
            ("d3d9", "present_swap") => &mut offsets.d3d9_present_swap,
            ("d3d9", "d3d9_clsoff") => &mut offsets.d3d9_class,
            ("d3d9", "is_d3d9ex_clsoff") => &mut offsets.d3d9_is_ex_class,
            ("dxgi", "present") => &mut offsets.dxgi_present,
            ("dxgi", "present1") => &mut offsets.dxgi_present1,
            ("dxgi", "resize") => &mut offsets.dxgi_resize,
            ("dxgi", "release") => &mut offsets.dxgi_release,
            _ => continue,
        };
        *field = value;
    }
    offsets
}
