use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use anyhow::{Context, Result};

use crate::{games::Running, settings};

/// OBS's graphics hook for `running`, unless its anti-cheat would object to
/// a hook loading into it.
pub fn files(running: &Running) -> Option<PathBuf> {
    static FILES: OnceLock<Option<PathBuf>> = OnceLock::new();
    if running.anti_cheat.is_some() {
        return None;
    }
    FILES
        .get_or_init(|| {
            prepare()
                .inspect_err(|error| eprintln!("Game capture is off: {error:#}"))
                .ok()
        })
        .clone()
}

/// Copies the hook out of Kadar's install folder, since games keep it loaded
/// after Kadar quits and a loaded file would stop Kadar from updating.
fn prepare() -> Result<PathBuf> {
    let bundled = sabine::resource_path("game-capture").context("Kadar ships no graphics hook")?;
    let root = settings::data_folder().join("game-capture");
    let folder = root.join(env!("CARGO_PKG_VERSION"));
    if !folder.exists() {
        let partial = root.join(format!("{}.partial", env!("CARGO_PKG_VERSION")));
        copy(&bundled, &partial)?;
        fs::rename(&partial, &folder)?;
    }
    for old in fs::read_dir(&root)?.flatten() {
        if old.path() != folder {
            let _ = fs::remove_dir_all(old.path());
        }
    }
    Ok(folder)
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for file in fs::read_dir(from)? {
        let file = file?;
        fs::copy(file.path(), to.join(file.file_name()))
            .with_context(|| format!("couldn't copy {}", file.path().display()))?;
    }
    Ok(())
}
