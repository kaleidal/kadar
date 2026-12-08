use sabine::{SabineProcessHandle, UpdateState, UpdateStatus, prelude::*};

use crate::{clipper::Request, desktop};

const MANIFEST: &str = include_str!("../../Sabine.toml");

pub fn launch(process: &SabineProcessHandle) {
    let updates = process.updates();
    updates.on_change(|state| desktop::offer_update(ready(state)));
    desktop::offer_update(ready(&updates.state()));
}

fn ready(state: &UpdateState) -> bool {
    state.status == UpdateStatus::Downloaded
}

/// The version of this build, as `Sabine.toml` names it.
pub fn version(_: Request) -> Result<String, BridgeError> {
    let version = MANIFEST
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
        .expect("Sabine.toml names the app's version");
    Ok(version.to_owned())
}
