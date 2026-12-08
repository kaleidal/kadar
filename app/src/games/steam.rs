use std::{
    fs,
    path::{Path, PathBuf},
};

use super::{Art, Game};

pub const PREFIX: &str = "steam:";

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

#[cfg(target_os = "windows")]
pub fn games() -> Vec<Game> {
    libraries()
        .into_iter()
        .filter_map(|library| fs::read_dir(library.join("steamapps")).ok())
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let app: u32 = entry
                .file_name()
                .to_str()?
                .strip_prefix("appmanifest_")?
                .strip_suffix(".acf")?
                .parse()
                .ok()?;
            let manifest = fs::read_to_string(entry.path()).ok()?;
            Some(Game {
                id: format!("{PREFIX}{app}"),
                name: values(&manifest, "name").next()?,
            })
        })
        .collect()
}

#[cfg(target_os = "windows")]
pub fn install_folder(app: u32) -> Option<PathBuf> {
    let manifest = format!("appmanifest_{app}.acf");
    libraries().into_iter().find_map(|library| {
        let steamapps = library.join("steamapps");
        let contents = fs::read_to_string(steamapps.join(&manifest)).ok()?;
        let folder = values(&contents, "installdir").next()?;
        Some(steamapps.join("common").join(folder))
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

#[cfg(target_os = "linux")]
fn roots() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    unique_roots(
        [
            ".local/share/Steam",
            ".steam/steam",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam",
        ]
        .into_iter()
        .map(|path| home.join(path)),
    )
}

#[cfg(target_os = "windows")]
fn roots() -> Vec<PathBuf> {
    unique_roots(
        windows_registry::CURRENT_USER
            .open(r"Software\Valve\Steam")
            .and_then(|key| key.get_string("SteamPath"))
            .map(PathBuf::from),
    )
}

fn unique_roots(candidates: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    candidates
        .into_iter()
        .filter(|path| path.join("steamapps").is_dir())
        .filter_map(|path| path.canonicalize().ok())
        .map(plain)
        .fold(Vec::new(), |mut roots, path| {
            if !roots.contains(&path) {
                roots.push(path);
            }
            roots
        })
}

/// The path without the `\\?\` that `canonicalize` puts in front on Windows.
/// The page loads art through a file URL, which can't carry it.
fn plain(path: PathBuf) -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(rest) = path.to_str().and_then(|path| path.strip_prefix(r"\\?\"))
        && !rest.starts_with(r"UNC\")
    {
        return PathBuf::from(rest);
    }
    path
}

fn values<'a>(vdf: &'a str, key: &'a str) -> impl Iterator<Item = String> + 'a {
    vdf.lines().filter_map(move |line| {
        let mut parts = line.split('"').skip(1).step_by(2);
        (parts.next()? == key).then(|| parts.next().map(|value| value.replace("\\\\", "\\")))?
    })
}
