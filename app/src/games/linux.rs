use std::{
    collections::{BTreeMap, HashMap},
    fs,
};

const STEAM_VARIABLES: [&[u8]; 2] = [b"SteamAppId=", b"SteamGameId="];

#[derive(Default)]
pub struct Processes {
    known: HashMap<u32, Option<u32>>,
}

impl Processes {
    pub fn steam_games(&mut self) -> BTreeMap<u32, u32> {
        let Ok(entries) = fs::read_dir("/proc") else {
            return BTreeMap::new();
        };
        let alive: Vec<u32> = entries
            .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
            .collect();
        self.known.retain(|pid, _| alive.contains(pid));
        for pid in alive {
            self.known.entry(pid).or_insert_with(|| steam_app(pid));
        }
        self.known
            .iter()
            .filter_map(|(pid, app)| Some(((*app)?, *pid)))
            .collect()
    }
}

pub fn executable(pid: u32) -> Option<String> {
    let path = fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let name = path.file_stem()?.to_string_lossy().into_owned();
    Some(name)
}

fn steam_app(pid: u32) -> Option<u32> {
    let environment = fs::read(format!("/proc/{pid}/environ")).ok()?;
    environment.split(|byte| *byte == 0).find_map(|variable| {
        STEAM_VARIABLES
            .iter()
            .find_map(|name| variable.strip_prefix(*name))
            .and_then(|value| std::str::from_utf8(value).ok()?.parse().ok())
            .filter(|id: &u32| *id != 0)
    })
}
