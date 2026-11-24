#[cfg(target_os = "linux")]
mod linux;
mod steam;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
use self::windows::{Processes, executable};
#[cfg(target_os = "linux")]
use linux::{Processes, executable};

use std::{collections::BTreeMap, thread, time::Duration};

use serde::{Deserialize, Serialize};
use specta::Type;

const POLL: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Game {
    pub id: String,
    pub name: String,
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
    let art = game.steam_app().map(steam::art).unwrap_or_default();
    GameInfo {
        id: game.id.clone(),
        name: game.name.clone(),
        cover: art.cover,
        hero: art.hero,
        logo: art.logo,
    }
}

fn unlisted(app: u32, pid: u32) -> Game {
    Game {
        id: format!("{}{app}", steam::PREFIX),
        name: executable(pid).unwrap_or_else(|| format!("Steam game {app}")),
    }
}

pub fn watch(changed: impl Fn(Option<Running>) + Send + 'static) {
    thread::Builder::new()
        .name("kadar-games".into())
        .spawn(move || {
            let mut processes = Processes::default();
            let mut current: Option<(u32, Option<isize>)> = None;
            loop {
                let running: BTreeMap<u32, u32> = processes.steam_games();
                let app = current
                    .map(|(app, _)| app)
                    .filter(|app| running.contains_key(app))
                    .or_else(|| running.keys().next().copied());
                let next = app.map(|app| (app, window(running[&app])));
                if next != current {
                    current = next;
                    changed(next.map(|(app, window)| Running {
                        game: steam::game(app).unwrap_or_else(|| unlisted(app, running[&app])),
                        window,
                    }));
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
