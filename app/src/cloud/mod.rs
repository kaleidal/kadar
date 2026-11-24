mod api;
mod discord;
mod session;
mod types;
mod upload;

use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use sabine::{BridgeEvent, BridgeEventEmitter, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::library;
use api::Failure;
use types::{Account, DiscordSignIn, NewShare, Share, UploadProgress};

pub const UPLOAD: BridgeEvent<UploadProgress> = BridgeEvent::new("cloud.upload");
pub const DISCORD: BridgeEvent<DiscordSignIn> = BridgeEvent::new("cloud.discord");

const UNAUTHORIZED: u16 = 401;

static EVENTS: OnceLock<BridgeEventEmitter> = OnceLock::new();

pub fn launch(events: BridgeEventEmitter) {
    EVENTS.get_or_init(|| events);
}

fn emit<T: Serialize>(event: &BridgeEvent<T>, payload: &T) {
    EVENTS
        .get()
        .expect("the cloud starts with the app")
        .send(event, payload);
}

#[derive(Deserialize, Type)]
pub struct Request {}

#[derive(Deserialize, Type)]
pub struct SignIn {
    email: String,
    password: String,
}

#[derive(Deserialize, Type)]
pub struct SignUp {
    name: String,
    email: String,
    password: String,
}

#[derive(Deserialize, Type)]
pub struct ShareClip {
    path: String,
    clip: Option<String>,
}

#[derive(Deserialize, Type)]
pub struct Rename {
    id: String,
    title: String,
}

#[derive(Deserialize, Type)]
pub struct Remove {
    id: String,
}

#[derive(Serialize, Type)]
pub struct Link {
    url: String,
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    tokio::task::spawn_blocking(work)
        .await
        .expect("cloud requests don't panic")
}

async fn signed_in(token: String) -> Result<Account, BridgeError> {
    let account = {
        let token = token.clone();
        blocking(move || api::account(&token)).await?
    };
    session::keep(token).await?;
    Ok(account)
}

pub async fn account(_: Request) -> Result<Option<Account>, BridgeError> {
    let Some(token) = session::token().await? else {
        return Ok(None);
    };
    match blocking(move || api::account(&token)).await {
        Ok(account) => Ok(Some(account)),
        Err(Failure {
            status: UNAUTHORIZED,
            ..
        }) => {
            session::forget().await?;
            Ok(None)
        }
        Err(failure) => Err(failure.into()),
    }
}

pub async fn sign_in(request: SignIn) -> Result<Account, BridgeError> {
    let token = blocking(move || api::sign_in(request.email.trim(), &request.password)).await?;
    signed_in(token).await
}

pub async fn sign_up(request: SignUp) -> Result<Account, BridgeError> {
    let token = blocking(move || {
        api::sign_up(request.name.trim(), request.email.trim(), &request.password)
    })
    .await?;
    signed_in(token).await
}

pub async fn discord(_: Request) -> Result<Link, BridgeError> {
    let pending = discord::listen().await?;
    let url = pending.url.clone();
    sabine::async_runtime().spawn(async move {
        let outcome = async {
            let one_time = pending.token().await?;
            let token = blocking(move || api::redeem(&one_time)).await?;
            signed_in(token).await
        }
        .await;
        emit(
            &DISCORD,
            &match outcome {
                Ok(account) => DiscordSignIn::SignedIn { account },
                Err(error) => DiscordSignIn::Failed {
                    message: error.message,
                },
            },
        );
    });
    Ok(Link { url })
}

pub async fn sign_out(_: Request) -> Result<(), BridgeError> {
    if let Some(token) = session::token().await? {
        blocking(move || api::sign_out(&token)).await?;
    }
    session::forget().await
}

pub async fn upgrade(_: Request) -> Result<Link, BridgeError> {
    let token = session::required().await?;
    let url = blocking(move || api::checkout(&token)).await?;
    Ok(Link { url })
}

pub async fn shares(_: Request) -> Result<Vec<Share>, BridgeError> {
    let token = session::required().await?;
    Ok(blocking(move || api::shares(&token)).await?)
}

pub async fn rename(request: Rename) -> Result<Share, BridgeError> {
    let token = session::required().await?;
    Ok(blocking(move || api::rename(&token, &request.id, request.title.trim())).await?)
}

pub async fn remove(request: Remove) -> Result<(), BridgeError> {
    let token = session::required().await?;
    Ok(blocking(move || api::remove(&token, &request.id)).await?)
}

pub async fn share(request: ShareClip) -> Result<Share, BridgeError> {
    let token = session::required().await?;
    let path = PathBuf::from(request.path);
    if path.extension().is_none_or(|extension| extension != "mp4") {
        return Err(BridgeError::new("Only MP4 clips can be shared"));
    }
    let clip = request.clip.map_or_else(|| path.clone(), PathBuf::from);
    tokio::task::spawn_blocking(move || upload(&token, &path, &clip))
        .await
        .expect("uploads don't panic")
}

fn unreadable(error: std::io::Error) -> BridgeError {
    BridgeError::new(format!("Couldn't read the clip: {error}"))
}

fn upload(token: &str, path: &Path, clip: &Path) -> Result<Share, BridgeError> {
    let source = library::source(clip);
    let thumbnail = source
        .thumbnail
        .ok_or_else(|| BridgeError::new("This clip has no thumbnail yet"))
        .and_then(|thumbnail| fs::read(thumbnail).map_err(unreadable))?;
    let probe = library::measure(path).map_err(unreadable)?;
    let size = fs::metadata(path).map_err(unreadable)?.len();
    let upload = api::create(
        token,
        &NewShare {
            title: source.name,
            game: source.game,
            size,
            duration: probe.duration,
            width: probe.width,
            height: probe.height,
        },
    )?;
    let finish = || -> Result<Share, BridgeError> {
        api::thumbnail(token, &upload.id, &thumbnail)?;
        let report = |sent: u64| {
            emit(
                &UPLOAD,
                &UploadProgress {
                    id: upload.id.clone(),
                    path: path.to_string_lossy().into_owned(),
                    sent: sent as f64,
                    total: size as f64,
                },
            )
        };
        let parts = upload::send(path, &upload, &upload::Progress::new(size, &report))?;
        Ok(api::complete(token, &upload.id, &parts)?)
    };
    finish().inspect_err(|_| {
        if let Err(failure) = api::remove(token, &upload.id) {
            eprintln!("Couldn't cancel an unfinished share: {}", failure.message);
        }
    })
}
