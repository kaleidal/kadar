#[cfg(target_os = "linux")]
mod kestrel;

use std::collections::HashMap;

use sabine::{AppEvent, BridgeEventEmitter, CommandError};
use serde::Serialize;
use specta::Type;

use crate::clipper::Request;

pub const LUFT: AppEvent<Luft> = AppEvent::new("appearance.luft");

#[derive(Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Luft {
    light: HashMap<String, String>,
    dark: HashMap<String, String>,
    pure_black: bool,
    square: bool,
}

#[cfg(target_os = "linux")]
pub async fn luft(_: Request) -> Result<Option<Luft>, CommandError> {
    Ok(kestrel::current().await)
}

#[cfg(not(target_os = "linux"))]
pub async fn luft(_: Request) -> Result<Option<Luft>, CommandError> {
    Ok(None)
}

#[cfg(target_os = "linux")]
pub fn launch(events: BridgeEventEmitter) {
    sabine::async_runtime().spawn(kestrel::watch(events));
}

#[cfg(not(target_os = "linux"))]
pub fn launch(_: BridgeEventEmitter) {}
