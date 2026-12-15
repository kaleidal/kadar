use sabine::{Secrets, prelude::*};
use tokio::sync::Mutex;

use crate::settings::APP_ID;

const KEY: &str = "session";

static CACHED: Mutex<Option<Option<String>>> = Mutex::const_new(None);

fn secrets() -> Secrets {
    Secrets::new(APP_ID)
}

fn failed(error: String) -> CommandError {
    CommandError::new(format!("Couldn't reach your keyring: {error}"))
}

pub async fn token() -> Result<Option<String>, CommandError> {
    let mut cached = CACHED.lock().await;
    if let Some(token) = &*cached {
        return Ok(token.clone());
    }
    let token = secrets().get(KEY).await.map_err(failed)?;
    *cached = Some(token.clone());
    Ok(token)
}

pub async fn required() -> Result<String, CommandError> {
    token()
        .await?
        .ok_or_else(|| CommandError::new("Sign in to share clips"))
}

pub async fn keep(token: String) -> Result<(), CommandError> {
    let mut cached = CACHED.lock().await;
    secrets().set(KEY, &token).await.map_err(failed)?;
    *cached = Some(Some(token));
    Ok(())
}

pub async fn forget() -> Result<(), CommandError> {
    let mut cached = CACHED.lock().await;
    secrets().delete(KEY).await.map_err(failed)?;
    *cached = Some(None);
    Ok(())
}
