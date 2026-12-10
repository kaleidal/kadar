#[cfg(target_os = "windows")]
mod anticheat;
#[cfg(target_os = "windows")]
mod epic;
mod heroic;
#[cfg(target_os = "windows")]
mod installed;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod lutris;
mod steam;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
use self::windows::{Processes, executable, program};
#[cfg(target_os = "linux")]
use linux::{Processes, executable, program};

use std::{collections::BTreeMap, thread, time::Duration};

use serde::{Deserialize, Serialize};
use specta::Type;

const POLL: Duration = Duration::from_secs(2);
#[cfg(target_os = "linux")]
const NATIVE: &str = "native:";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Type)]
pub struct Game {
    pub id: String,
    pub name: String,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Launch {
    Steam(u32),
    Named(Game),
    #[cfg(target_os = "linux")]
    GameMode(u32),
}

impl Game {
    pub fn steam_app(&self) -> Option<u32> {
        self.id.strip_prefix(steam::PREFIX)?.parse().ok()
    }
}

#[derive(Clone, PartialEq)]
pub struct Running {
    pub game: Game,
    pub window: Option<isize>,
    pub program: Option<String>,
    pub anti_cheat: Option<&'static str>,
}

#[derive(Default)]
pub struct Art {
    pub cover: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
}

#[derive(Clone, Serialize, Type)]
pub struct GameInfo {
    id: String,
    name: String,
    cover: Option<String>,
    hero: Option<String>,
    logo: Option<String>,
}

pub fn info(game: &Game) -> GameInfo {
    let art = art(&game.id);
    GameInfo {
        id: game.id.clone(),
        name: game.name.clone(),
        cover: art.cover,
        hero: art.hero,
        logo: art.logo,
    }
}

#[cfg(target_os = "windows")]
pub fn installed() -> Vec<Game> {
    installed::games()
        .into_iter()
        .map(|(_, game)| game)
        .chain(steam::games())
        .collect()
}

/// The game among `installed` with this name, for clips that only know a game by name.
#[cfg(target_os = "windows")]
pub fn named(installed: &[Game], name: &str) -> Game {
    installed
        .iter()
        .find(|game| game.name.eq_ignore_ascii_case(name))
        .cloned()
        .unwrap_or_else(|| Game {
            id: format!("named:{}", name.to_lowercase()),
            name: name.to_string(),
        })
}

fn art(id: &str) -> Art {
    if let Some(app) = id.strip_prefix(steam::PREFIX) {
        return app.parse().map(steam::art).unwrap_or_default();
    }
    #[cfg(target_os = "windows")]
    if let Some(app) = id.strip_prefix(epic::PREFIX) {
        let art = epic::art(app);
        if art.cover.is_some() || art.hero.is_some() {
            return art;
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(slug) = id.strip_prefix(lutris::PREFIX) {
        return lutris::art(slug);
    }
    id.split_once(':')
        .map(|(store, app)| heroic::art(store, app))
        .unwrap_or_default()
}

fn resolve(launch: &Launch, pid: u32) -> Game {
    match launch {
        Launch::Steam(app) => steam::game(*app).unwrap_or_else(|| Game {
            id: format!("{}{app}", steam::PREFIX),
            name: executable(pid).unwrap_or_else(|| format!("Steam game {app}")),
        }),
        Launch::Named(game) => game.clone(),
        #[cfg(target_os = "linux")]
        Launch::GameMode(pid) => {
            let name = executable(*pid).unwrap_or_else(|| "Game".into());
            Game {
                id: format!("{NATIVE}{name}"),
                name,
            }
        }
    }
}

pub fn watch(changed: impl Fn(Option<Running>) + Send + 'static) {
    thread::Builder::new()
        .name("kadar-games".into())
        .spawn(move || {
            let mut processes = Processes::default();
            let mut current: Option<(Launch, Option<isize>)> = None;
            loop {
                let running: BTreeMap<Launch, u32> = processes.running();
                let launch = current
                    .as_ref()
                    .map(|(launch, _)| launch)
                    .filter(|launch| running.contains_key(launch))
                    .or_else(|| running.keys().next())
                    .cloned();
                let next = launch.map(|launch| {
                    let window = window(running[&launch]);
                    (launch, window)
                });
                if next != current {
                    changed(next.as_ref().map(|(launch, window)| Running {
                        game: resolve(launch, running[launch]),
                        window: *window,
                        program: program(running[launch]),
                        anti_cheat: anti_cheat(running[launch]),
                    }));
                    current = next;
                }
                thread::sleep(POLL);
            }
        })
        .expect("the game watcher thread starts");
}

#[cfg(target_os = "linux")]
fn window(_: u32) -> Option<isize> {
    None
}

#[cfg(target_os = "windows")]
fn window(pid: u32) -> Option<isize> {
    self::windows::window(pid)
}

#[cfg(target_os = "linux")]
fn anti_cheat(_: u32) -> Option<&'static str> {
    None
}

#[cfg(target_os = "windows")]
fn anti_cheat(pid: u32) -> Option<&'static str> {
    anticheat::detect(&self::windows::image(pid)?)
}
