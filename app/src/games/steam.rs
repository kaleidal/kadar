use std::{
    fs,
    path::{Path, PathBuf},
};

use super::Game;

pub const PREFIX: &str = "steam:";

#[derive(Default)]
pub struct Art {
    pub cover: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
}

pub fn game(app: u32) -> Option<Game> {
    let manifest = format!("appmanifest_{app}.acf");
    let name = libraries().into_iter().find_map(|library| {
        let contents = fs::read_to_string(library.join("steamapps").join(&manifest)).ok()?;
        values(&contents, "name").next()
    })?;
    Some(Game {
        id: format!("{PREFIX}{app}"),
        name,
    })
}

pub fn art(app: u32) -> Art {
    let Some(folder) = roots()
        .into_iter()
        .map(|root| root.join("appcache/librarycache").join(app.to_string()))
        .find(|folder| folder.is_dir())
    else {
        return Art::default();
    };
    Art {
        cover: find(&folder, "library_600x900.jpg")
            .or_else(|| find(&folder, "library_capsule.jpg")),
        hero: find(&folder, "library_hero.jpg"),
        logo: find(&folder, "logo.png"),
    }
}

fn find(folder: &Path, name: &str) -> Option<String> {
    let direct = folder.join(name);
    if direct.is_file() {
        return Some(direct.to_string_lossy().into_owned());
    }
    fs::read_dir(folder)
        .ok()?
        .filter_map(|entry| Some(entry.ok()?.path().join(name)))
        .find(|path| path.is_file())
        .map(|path| path.to_string_lossy().into_owned())
}

fn libraries() -> Vec<PathBuf> {
    let mut libraries = Vec::new();
    for root in roots() {
        if let Ok(folders) = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            libraries.extend(values(&folders, "path").map(PathBuf::from));
        }
        libraries.push(root);
    }
    libraries.dedup();
    libraries
}

fn roots() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    [
        ".local/share/Steam",
        ".steam/steam",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
    ]
    .into_iter()
    .map(|path| home.join(path))
    .filter(|path| path.join("steamapps").is_dir())
    .filter_map(|path| path.canonicalize().ok())
    .fold(Vec::new(), |mut roots, path| {
        if !roots.contains(&path) {
            roots.push(path);
        }
        roots
    })
}

fn values<'a>(vdf: &'a str, key: &'a str) -> impl Iterator<Item = String> + 'a {
    vdf.lines().filter_map(move |line| {
        let mut parts = line.split('"').skip(1).step_by(2);
        (parts.next()? == key).then(|| parts.next().map(|value| value.replace("\\\\", "\\")))?
    })
}
