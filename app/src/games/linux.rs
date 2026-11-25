use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
};

use super::{Game, Launch, heroic, lutris};

const GAMEMODE_LIBRARY: &str = "libgamemodeauto";

#[derive(Default)]
pub struct Processes {
    known: HashMap<u32, Option<Launch>>,
}

impl Processes {
    pub fn running(&mut self) -> BTreeMap<Launch, u32> {
        let Ok(entries) = fs::read_dir("/proc") else {
            return BTreeMap::new();
        };
        let alive: HashSet<u32> = entries
            .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
            .collect();
        self.known.retain(|pid, _| alive.contains(pid));
        for pid in alive {
            self.known.entry(pid).or_insert_with(|| launch(pid));
        }
        let mut largest: BTreeMap<Launch, (u32, u64)> = BTreeMap::new();
        for (pid, launch) in &self.known {
            let Some(launch) = launch else { continue };
            let size = resident(*pid);
            let slot = largest.entry(launch.clone()).or_insert((*pid, size));
            if size > slot.1 {
                *slot = (*pid, size);
            }
        }
        let native = largest
            .iter()
            .filter(|(launch, _)| matches!(launch, Launch::GameMode(_)))
            .max_by_key(|(_, (_, size))| *size)
            .map(|(_, (pid, _))| *pid);
        largest
            .into_iter()
            .filter(|(launch, _)| !matches!(launch, Launch::GameMode(_)))
            .map(|(launch, (pid, _))| (launch, pid))
            .chain(native.map(|pid| (Launch::GameMode(pid), pid)))
            .collect()
    }
}

pub fn executable(pid: u32) -> Option<String> {
    let path = fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let name = path.file_stem()?.to_string_lossy().into_owned();
    Some(name)
}

pub fn program(pid: u32) -> Option<String> {
    let path = fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    Some(path.file_name()?.to_string_lossy().into_owned())
}

#[derive(Default)]
struct Environment<'a> {
    steam: Option<u32>,
    lutris: bool,
    name: Option<&'a str>,
    heroic_app: Option<&'a str>,
    heroic_store: Option<&'a str>,
    gamemode: bool,
}

impl<'a> Environment<'a> {
    fn read(environment: &'a [u8]) -> Self {
        let mut found = Self::default();
        for variable in environment.split(|byte| *byte == 0) {
            let Some(split) = variable.iter().position(|byte| *byte == b'=') else {
                continue;
            };
            let Ok(value) = std::str::from_utf8(&variable[split + 1..]) else {
                continue;
            };
            match &variable[..split] {
                b"SteamAppId" | b"SteamGameId" if found.steam.is_none() => {
                    found.steam = value.parse().ok().filter(|id| *id != 0);
                }
                b"LUTRIS_GAME_UUID" => found.lutris = true,
                b"GAME_NAME" => found.name = Some(value),
                b"HEROIC_APP_NAME" => found.heroic_app = Some(value),
                b"HEROIC_APP_SOURCE" => found.heroic_store = Some(value),
                b"LD_PRELOAD" => found.gamemode = value.contains(GAMEMODE_LIBRARY),
                _ => {}
            }
        }
        found
    }

    fn launch(&self, pid: u32) -> Option<Launch> {
        if let Some(app) = self.steam {
            return Some(Launch::Steam(app));
        }
        if self.lutris
            && let Some(name) = self.name
        {
            return Some(Launch::Named(lutris::game(name)));
        }
        if let (Some(store), Some(app)) = (self.heroic_store, self.heroic_app) {
            return Some(Launch::Named(heroic::game(store, app).unwrap_or_else(
                || Game {
                    id: format!("{store}:{app}"),
                    name: app.to_owned(),
                },
            )));
        }
        self.gamemode.then_some(Launch::GameMode(pid))
    }
}

fn launch(pid: u32) -> Option<Launch> {
    let environment = fs::read(format!("/proc/{pid}/environ")).ok()?;
    Environment::read(&environment).launch(pid)
}

fn resident(pid: u32) -> u64 {
    fs::read_to_string(format!("/proc/{pid}/statm"))
        .ok()
        .and_then(|statm| statm.split_whitespace().nth(1)?.parse().ok())
        .unwrap_or(0)
}
