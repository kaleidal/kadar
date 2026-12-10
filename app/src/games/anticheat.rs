use std::{fs, path::Path};

const LEVELS: usize = 4;

const MARKERS: &[(&str, &str)] = &[
    ("easyanticheat", "Easy Anti-Cheat"),
    ("easyanticheat_eos", "Easy Anti-Cheat"),
    ("start_protected_game.exe", "Easy Anti-Cheat"),
    ("battleye", "BattlEye"),
    ("beclient_x64.dll", "BattlEye"),
    ("eaanticheat.gameservicelauncher.exe", "EA Javelin"),
    ("eaanticheat.installer.exe", "EA Javelin"),
    ("gameguard", "nProtect GameGuard"),
    ("xigncode", "XIGNCODE3"),
    ("mhypbase.dll", "HoYoverse's anti-cheat"),
    ("anticheatexpert", "Anti-Cheat Expert"),
    ("robloxplayerbeta.exe", "Hyperion"),
];

const PUBLISHERS: &[(&str, &str)] = &[
    ("riot games", "Riot Vanguard"),
    ("call of duty", "Ricochet"),
];

/// The anti-cheat shipped with the game at `image`, found by the files it
/// installs next to the game.
pub fn detect(image: &Path) -> Option<&'static str> {
    let lowered = image.to_string_lossy().to_lowercase();
    if let Some((_, name)) = PUBLISHERS
        .iter()
        .find(|(folder, _)| lowered.contains(folder))
    {
        return Some(name);
    }
    image
        .ancestors()
        .skip(1)
        .take(LEVELS)
        .take_while(|folder| {
            folder
                .file_name()
                .is_some_and(|name| !name.eq_ignore_ascii_case("common"))
        })
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .find_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            MARKERS
                .iter()
                .find(|(marker, _)| name == *marker)
                .map(|(_, name)| *name)
        })
}
