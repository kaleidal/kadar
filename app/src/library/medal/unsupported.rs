use sabine::{BridgeEventEmitter, prelude::*};

use super::{Cancel, MedalPlan, Request};

pub fn launch(_: BridgeEventEmitter) {}

pub async fn preflight(_: Request) -> Result<MedalPlan, CommandError> {
    Err(unsupported())
}

pub fn import(_: Request) -> Result<(), CommandError> {
    Err(unsupported())
}

pub fn cancel(_: Cancel) -> Result<(), CommandError> {
    Ok(())
}

fn unsupported() -> CommandError {
    CommandError::new("Importing from Medal works on Windows")
}
