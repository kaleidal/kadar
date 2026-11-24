use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::SystemTime,
};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::Art;
use crate::settings;

const RESIZED_COVER: &str = "?h=400&resize=1&w=300";
const IMAGES: &str = "images-cache";
const ART: &str = "art";
#[cfg(target_os = "linux")]
const SANDBOXED: &[&str] = &[".var/app/com.heroicgameslauncher.hgl/config/heroic"];
#[cfg(target_os = "windows")]
const SANDBOXED: &[&str] = &[];

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct Entry {
    app_name: String,
    title: String,
    art_square: String,
    art_cover: String,
    art_background: String,
    art_logo: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Library {
    library: Vec<Entry>,
    games: Vec<Entry>,
}

struct Loaded {
    modified: SystemTime,
    entries: Vec<Entry>,
}

static LIBRARIES: Mutex<Option<HashMap<PathBuf, Loaded>>> = Mutex::new(None);

#[cfg(target_os = "linux")]
pub fn game(store: &str, app: &str) -> Option<super::Game> {
    let (_, entry) = find(store, app)?;
    Some(super::Game {
        id: format!("{store}:{app}"),
        name: entry.title,
    })
}

pub fn art(store: &str, app: &str) -> Art {
    let Some((root, entry)) = find(store, app) else {
        return Art::default();
    };
    let images = root.join(IMAGES);
    Art {
        cover: image(&images, &entry.art_square).or_else(|| image(&images, &entry.art_cover)),
        hero: image(&images, &entry.art_background).or_else(|| image(&images, &entry.art_cover)),
        logo: image(&images, &entry.art_logo),
    }
}

fn library(store: &str) -> Option<&'static str> {
    Some(match store {
        "epic" => "store_cache/legendary_library.json",
        "gog" => "store_cache/gog_library.json",
        "amazon" => "store_cache/nile_library.json",
        "zoom" => "store_cache/zoom_library.json",
        "sideload" => "sideload_apps/library.json",
        _ => return None,
    })
}

fn find(store: &str, app: &str) -> Option<(PathBuf, Entry)> {
    let file = library(store)?;
    let mut libraries = LIBRARIES.lock().expect("Heroic library lock is poisoned");
    let libraries = libraries.get_or_insert_with(HashMap::new);
    roots().into_iter().find_map(|root| {
        let path = root.join(file);
        let modified = fs::metadata(&path).and_then(|meta| meta.modified()).ok()?;
        let loaded = libraries.entry(path.clone()).or_insert_with(|| Loaded {
            modified: SystemTime::UNIX_EPOCH,
            entries: Vec::new(),
        });
        if loaded.modified != modified {
            *loaded = Loaded {
                modified,
                entries: entries(&path),
            };
        }
        let entry = loaded.entries.iter().find(|entry| entry.app_name == app)?;
        Some((root, entry.clone()))
    })
}

fn entries(path: &Path) -> Vec<Entry> {
    let library: Library = fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    [library.library, library.games].concat()
}

fn image(images: &Path, source: &str) -> Option<String> {
    if source.is_empty() {
        return None;
    }
    let local = PathBuf::from(source.strip_prefix("file://").unwrap_or(source));
    if local.is_absolute() {
        return local
            .is_file()
            .then(|| local.to_string_lossy().into_owned());
    }
    [source.to_owned(), format!("{source}{RESIZED_COVER}")]
        .iter()
        .map(|url| digest(url))
        .find(|name| images.join(name).is_file())
        .and_then(|name| servable(&images.join(&name), &name))
}

fn servable(cached: &Path, name: &str) -> Option<String> {
    let copy = settings::data_folder()
        .join(ART)
        .join(format!("{name}.jpg"));
    if !copy.is_file() {
        fs::create_dir_all(copy.parent()?).ok()?;
        fs::copy(cached, &copy).ok()?;
    }
    Some(copy.to_string_lossy().into_owned())
}

fn digest(url: &str) -> String {
    Sha256::digest(url.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn roots() -> Vec<PathBuf> {
    let installed = dirs::config_dir().map(|config| config.join("heroic"));
    let sandboxed = dirs::home_dir()
        .into_iter()
        .flat_map(|home| SANDBOXED.iter().map(move |path| home.join(path)));
    installed.into_iter().chain(sandboxed).collect()
}
