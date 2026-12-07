use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::{Duration, SystemTime},
};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{Art, Game};
use crate::settings;

pub const PREFIX: &str = "epic:";

const MANIFESTS: &str = r"Epic\EpicGamesLauncher\Data\Manifests";
const LAUNCHER_KEY: &str = r"Software\Epic Games\EpicGamesLauncher";
const LAUNCHER_DATA: &str = "com.epicgames.eglv2";
const INSTALLATIONS: &str = "installations.jsonl";
const CATALOG: &str = r"cache\prod\catalog-cache.json";
const ENGINE_NAMESPACE: &str = "ue";
const COVER: &str = "DieselGameBoxTall";
const HERO: &str = "DieselGameBox";
const COVER_SIZE: &str = "?h=400&resize=1&w=300";
const HERO_SIZE: &str = "?h=720&resize=1&w=1280";
const ART: &str = "art";
const DOWNLOAD: Duration = Duration::from_secs(15);

/// Every installed Epic game with the folder it lives in. The Epic Games
/// Launcher keeps one `.item` manifest per game in ProgramData, and the newer
/// launcher keeps a log of installations in its own data folder instead.
pub fn games() -> Vec<(PathBuf, Game)> {
    let mut games = installations();
    let known: HashSet<String> = games.iter().map(|(_, game)| game.id.clone()).collect();
    games.extend(
        manifests()
            .into_iter()
            .filter(|(_, game)| !known.contains(&game.id)),
    );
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

fn manifests() -> Vec<(PathBuf, Game)> {
    let Some(folder) = env::var_os("PROGRAMDATA").map(|data| PathBuf::from(data).join(MANIFESTS))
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
                        id: format!("{PREFIX}{}", manifest.app_name),
                        name: manifest.display_name,
                    },
                )
            })
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Installation {
    installation_id: String,
    #[serde(default)]
    deleted: bool,
    dir: Option<PathBuf>,
    namespace: Option<String>,
    item_id: Option<String>,
    artifact_id: Option<String>,
}

/// The newer launcher appends a line to `installations.jsonl` every time an
/// installation changes, so the last line for each installation wins and a
/// `deleted` line means it was uninstalled.
fn installations() -> Vec<(PathBuf, Game)> {
    let Some(folder) = launcher_data() else {
        return Vec::new();
    };
    let Ok(log) = fs::read_to_string(folder.join(INSTALLATIONS)) else {
        return Vec::new();
    };
    let mut latest: HashMap<String, Installation> = HashMap::new();
    for line in log.lines() {
        if let Ok(installation) = serde_json::from_str::<Installation>(line) {
            latest.insert(installation.installation_id.clone(), installation);
        }
    }
    let catalog = catalog(&folder);
    latest
        .into_values()
        .filter(|installation| {
            !installation.deleted && installation.namespace.as_deref() != Some(ENGINE_NAMESPACE)
        })
        .filter_map(|installation| {
            let app = installation.artifact_id?;
            let item = installation
                .item_id
                .as_ref()
                .and_then(|id| catalog.items.get(id))
                .map(|entry| &entry.item);
            if item.is_some_and(|item| item.main_game_item.is_some()) {
                return None;
            }
            let name = item
                .map(|item| item.title.clone())
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| app.clone());
            Some((
                installation.dir?,
                Game {
                    id: format!("{PREFIX}{app}"),
                    name,
                },
            ))
        })
        .collect()
}

fn launcher_data() -> Option<PathBuf> {
    windows_registry::CURRENT_USER
        .open(LAUNCHER_KEY)
        .and_then(|key| key.get_string("AppDataPath"))
        .ok()
        .map(PathBuf::from)
        .filter(|folder| folder.is_dir())
        .or_else(|| {
            env::var_os("LOCALAPPDATA")
                .map(|data| PathBuf::from(data).join(LAUNCHER_DATA))
                .filter(|folder| folder.is_dir())
        })
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Catalog {
    items: HashMap<String, CatalogEntry>,
}

#[derive(Deserialize)]
struct CatalogEntry {
    item: Item,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Item {
    title: String,
    key_images: Vec<KeyImage>,
    release_info: Vec<Release>,
    main_game_item: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct KeyImage {
    #[serde(rename = "type")]
    kind: String,
    url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Release {
    app_id: String,
}

fn catalog(folder: &Path) -> Catalog {
    fs::read(folder.join(CATALOG))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

struct Loaded {
    modified: SystemTime,
    art: HashMap<String, (Option<String>, Option<String>)>,
}

static CATALOG_ART: Mutex<Option<Loaded>> = Mutex::new(None);
static FETCHING: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

/// Cover and hero art for an Epic game from the launcher's catalog cache. The
/// images are downloaded once in the background, so the first ask for a new
/// game comes back empty and later ones find the saved copies.
pub fn art(app: &str) -> Art {
    let Some((cover, hero)) = catalog_art(app) else {
        return Art::default();
    };
    Art {
        cover: cover.and_then(|url| saved(&format!("{url}{COVER_SIZE}"))),
        hero: hero.and_then(|url| saved(&format!("{url}{HERO_SIZE}"))),
        logo: None,
    }
}

fn catalog_art(app: &str) -> Option<(Option<String>, Option<String>)> {
    let folder = launcher_data()?;
    let modified = fs::metadata(folder.join(CATALOG))
        .and_then(|meta| meta.modified())
        .ok()?;
    let mut loaded = CATALOG_ART.lock().expect("Epic catalog lock is poisoned");
    if loaded
        .as_ref()
        .is_none_or(|loaded| loaded.modified != modified)
    {
        let catalog = catalog(&folder);
        let art = catalog
            .items
            .into_values()
            .filter(|entry| entry.item.main_game_item.is_none())
            .flat_map(|entry| {
                let image = |kind: &str| {
                    entry
                        .item
                        .key_images
                        .iter()
                        .find(|image| image.kind == kind)
                        .map(|image| image.url.clone())
                };
                let images = (image(COVER), image(HERO));
                entry
                    .item
                    .release_info
                    .into_iter()
                    .map(move |release| (release.app_id, images.clone()))
            })
            .collect();
        *loaded = Some(Loaded { modified, art });
    }
    loaded.as_ref()?.art.get(app).cloned()
}

fn saved(url: &str) -> Option<String> {
    let name: String = Sha256::digest(url.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let copy = settings::data_folder()
        .join(ART)
        .join(format!("epic-{name}.jpg"));
    if copy.is_file() {
        return Some(copy.to_string_lossy().into_owned());
    }
    fetch(url.to_owned(), copy);
    None
}

fn fetch(url: String, copy: PathBuf) {
    let mut fetching = FETCHING.lock().expect("Epic art lock is poisoned");
    if !fetching
        .get_or_insert_with(HashSet::new)
        .insert(copy.clone())
    {
        return;
    }
    let _ = thread::Builder::new()
        .name("kadar-epic-art".into())
        .spawn(move || {
            let agent = ureq::Agent::config_builder()
                .timeout_global(Some(DOWNLOAD))
                .build()
                .new_agent();
            let Ok(mut answer) = agent.get(&url).call() else {
                return;
            };
            let Ok(bytes) = answer.body_mut().read_to_vec() else {
                return;
            };
            let Some(folder) = copy.parent() else {
                return;
            };
            let partial = copy.with_extension("part");
            if fs::create_dir_all(folder).is_ok() && fs::write(&partial, bytes).is_ok() {
                let _ = fs::rename(&partial, &copy);
            }
        });
}
