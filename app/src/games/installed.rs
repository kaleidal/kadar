use std::{env, path::PathBuf};

use rusqlite::{Connection, OpenFlags};

use super::{Game, epic};

const GOG_GAMES: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";
const AMAZON_GAMES: &str = r"Amazon Games\Data\Games\Sql\GameInstallInfo.sqlite";
const AMAZON_INSTALLED: &str =
    "SELECT Id, ProductTitle, InstallDirectory FROM DbSet WHERE Installed = 1";

pub fn games() -> Vec<(PathBuf, Game)> {
    let mut games = epic::games();
    games.extend(gog());
    games.extend(amazon());
    games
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
