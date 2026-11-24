use std::path::PathBuf;

use super::{Art, Game};

pub const PREFIX: &str = "lutris:";
const SANDBOXED: &str = ".var/app/net.lutris.Lutris/data/lutris";

pub fn game(name: &str) -> Game {
    let slug = slug(name);
    Game {
        id: format!("{PREFIX}{}", if slug.is_empty() { name } else { &slug }),
        name: name.to_owned(),
    }
}

pub fn art(slug: &str) -> Art {
    let cover = format!("{slug}.jpg");
    Art {
        cover: roots()
            .map(|root| root.join("coverart").join(&cover))
            .find(|path| path.is_file())
            .map(|path| path.to_string_lossy().into_owned()),
        ..Art::default()
    }
}

fn slug(name: &str) -> String {
    name.chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | ' ' | '\t')
        })
        .collect::<String>()
        .to_lowercase()
        .split(|character: char| character == '-' || character.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn roots() -> impl Iterator<Item = PathBuf> {
    [
        dirs::data_dir().map(|data| data.join("lutris")),
        dirs::home_dir().map(|home| home.join(SANDBOXED)),
    ]
    .into_iter()
    .flatten()
}
