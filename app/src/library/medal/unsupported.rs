use sabine::{BridgeEventEmitter, prelude::*};

use super::{Cancel, MedalPlan, Request};

pub fn launch(_: BridgeEventEmitter) {}

pub async fn preflight(_: Request) -> Result<MedalPlan, BridgeError> {
    Err(unsupported())
}

pub fn import(_: Request) -> Result<(), BridgeError> {
    Err(unsupported())
}

pub fn cancel(_: Cancel) -> Result<(), BridgeError> {
    Ok(())
}

fn unsupported() -> BridgeError {
    BridgeError::new("Importing from Medal works on Windows")
}
