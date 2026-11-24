use std::{env, fs, path::PathBuf};

use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;

use super::Game;

const EPIC_MANIFESTS: &str = r"Epic\EpicGamesLauncher\Data\Manifests";
const GOG_GAMES: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";
const AMAZON_GAMES: &str = r"Amazon Games\Data\Games\Sql\GameInstallInfo.sqlite";
const AMAZON_INSTALLED: &str =
    "SELECT Id, ProductTitle, InstallDirectory FROM DbSet WHERE Installed = 1";

pub fn games() -> Vec<(PathBuf, Game)> {
    let mut games = epic();
    games.extend(gog());
    games.extend(amazon());
    games
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Manifest {
    app_name: String,
    main_game_app_name: Option<String>,
    display_name: String,
    install_location: PathBuf,
    #[serde(default)]
    app_categories: Vec<String>,
}

impl Manifest {
    fn launchable(&self) -> bool {
        let category = |name: &str| self.app_categories.iter().any(|category| category == name);
        self.main_game_app_name
            .as_ref()
            .is_none_or(|main| *main == self.app_name)
            && !category("plugins")
            && (!category("addons") || category("addons/launchable"))
    }
}

fn epic() -> Vec<(PathBuf, Game)> {
    let Some(folder) =
        env::var_os("PROGRAMDATA").map(|data| PathBuf::from(data).join(EPIC_MANIFESTS))
    else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != "item" {
                return None;
            }
            let manifest: Manifest = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
            manifest.launchable().then(|| {
                (
                    manifest.install_location,
                    Game {
                        id: format!("epic:{}", manifest.app_name),
                        name: manifest.display_name,
                    },
                )
            })
        })
        .collect()
}

fn gog() -> Vec<(PathBuf, Game)> {
    let Ok(games) = windows_registry::LOCAL_MACHINE.open(GOG_GAMES) else {
        return Vec::new();
    };
    let Ok(ids) = games.keys() else {
        return Vec::new();
    };
    ids.filter_map(|id| {
        let game = games.open(&id).ok()?;
        if game
            .get_string("dependsOn")
            .is_ok_and(|parent| !parent.is_empty())
        {
            return None;
        }
        Some((
            PathBuf::from(game.get_string("path").ok()?),
            Game {
                id: format!("gog:{id}"),
                name: game.get_string("gameName").ok()?,
            },
        ))
    })
    .collect()
}

fn amazon() -> Vec<(PathBuf, Game)> {
    let Some(database) =
        env::var_os("LOCALAPPDATA").map(|data| PathBuf::from(data).join(AMAZON_GAMES))
    else {
        return Vec::new();
    };
    let Ok(connection) = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)
    else {
        return Vec::new();
    };
    let Ok(mut statement) = connection.prepare(AMAZON_INSTALLED) else {
        return Vec::new();
    };
    statement
        .query_map([], |row| {
            Ok((
                PathBuf::from(row.get::<_, String>(2)?),
                Game {
                    id: format!("amazon:{}", row.get::<_, String>(0)?),
                    name: row.get(1)?,
                },
            ))
        })
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default()
}
