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

use sabine::{AppEvent, BridgeEventEmitter, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{games::Game, library, settings};
use api::Failure;
use types::{Account, DiscordSignIn, NewShare, Share, UploadProgress};

pub const UPLOAD: AppEvent<UploadProgress> = AppEvent::new("cloud.upload");
pub const DISCORD: AppEvent<DiscordSignIn> = AppEvent::new("cloud.discord");

const UNAUTHORIZED: u16 = 401;

static EVENTS: OnceLock<BridgeEventEmitter> = OnceLock::new();

pub fn launch(events: BridgeEventEmitter) {
    EVENTS.get_or_init(|| events);
}

fn emit<T: Serialize>(event: &AppEvent<T>, payload: &T) {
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
    /// How many days the link lasts. Left out, it lasts as long as the plan allows.
    #[serde(default)]
    days: Option<u32>,
}

#[derive(Deserialize, Type)]
pub struct Rename {
    id: String,
    title: String,
}

#[derive(Deserialize, Type)]
pub struct Keep {
    id: String,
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

async fn signed_in(token: String) -> Result<Account, CommandError> {
    let account = {
        let token = token.clone();
        blocking(move || api::account(&token)).await?
    };
    session::keep(token).await?;
    Ok(account)
}

pub async fn account(_: Request) -> Result<Option<Account>, CommandError> {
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

pub async fn sign_in(request: SignIn) -> Result<Account, CommandError> {
    let token = blocking(move || api::sign_in(request.email.trim(), &request.password)).await?;
    signed_in(token).await
}

pub async fn sign_up(request: SignUp) -> Result<Account, CommandError> {
    let token = blocking(move || {
        api::sign_up(request.name.trim(), request.email.trim(), &request.password)
    })
    .await?;
    signed_in(token).await
}

pub async fn discord(_: Request) -> Result<Link, CommandError> {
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

pub async fn sign_out(_: Request) -> Result<(), CommandError> {
    if let Some(token) = session::token().await? {
        blocking(move || api::sign_out(&token)).await?;
    }
    session::forget().await
}

pub async fn delete_account(_: Request) -> Result<(), CommandError> {
    let token = session::required().await?;
    blocking(move || api::delete_account(&token)).await?;
    session::forget().await
}

pub async fn upgrade(_: Request) -> Result<Link, CommandError> {
    let token = session::required().await?;
    let url = blocking(move || api::checkout(&token)).await?;
    Ok(Link { url })
}

/// Every clip kept in the cloud, as the library lists them. The library leaves
/// out the ones it already has on this PC.
pub async fn clips(_: Request) -> Result<Vec<library::Clip>, CommandError> {
    let Some(token) = session::token().await? else {
        return Ok(Vec::new());
    };
    let shares = blocking(move || api::shares(&token)).await?;
    tokio::task::spawn_blocking(move || {
        forget_thumbnails(&shares);
        std::thread::scope(|scope| {
            let remotes: Vec<_> = shares
                .iter()
                .map(|share| scope.spawn(|| remote(share).clip()))
                .collect();
            remotes
                .into_iter()
                .map(|remote| remote.join().expect("thumbnails don't panic"))
                .collect()
        })
    })
    .await
    .map_err(|_| CommandError::new("Couldn't list your cloud clips"))
}

/// Downloads a cloud clip into the library.
pub async fn keep(request: Keep) -> Result<library::Clip, CommandError> {
    let token = session::required().await?;
    tokio::task::spawn_blocking(move || {
        let share = api::shares(&token)?
            .into_iter()
            .find(|share| share.id == request.id)
            .ok_or_else(|| CommandError::new("That clip isn't in the cloud anymore"))?;
        library::remote::keep(&remote(&share), |file| {
            Ok(api::download(&share.video, file)?)
        })
    })
    .await
    .expect("downloads don't panic")
}

fn remote(share: &Share) -> library::remote::Remote {
    library::remote::Remote {
        upload: share.upload(),
        video: share.video.clone(),
        thumbnail: thumbnail(share),
        title: share.title.clone(),
        game: share.game.as_ref().map(|name| Game {
            id: share
                .game_id
                .clone()
                .unwrap_or_else(|| format!("named:{}", name.to_lowercase())),
            name: name.clone(),
        }),
        recorded_at: share.recorded_at,
        duration: share.duration,
        width: share.width,
        height: share.height,
        size: share.size,
    }
}

fn thumbnails() -> PathBuf {
    settings::data_folder().join("cloud")
}

/// The share's thumbnail, downloaded the first time it's listed.
fn thumbnail(share: &Share) -> Option<PathBuf> {
    let path = thumbnails().join(format!("{}.jpg", share.id));
    if path.exists() {
        return Some(path);
    }
    fs::create_dir_all(thumbnails()).ok()?;
    let partial = path.with_extension("part");
    let downloaded = fs::File::create(&partial)
        .map_err(|error| error.to_string())
        .and_then(|mut file| {
            api::download(&share.thumbnail, &mut file).map_err(|failure| failure.message)
        })
        .and_then(|()| fs::rename(&partial, &path).map_err(|error| error.to_string()));
    match downloaded {
        Ok(()) => Some(path),
        Err(error) => {
            eprintln!("Couldn't download a cloud thumbnail: {error}");
            let _ = fs::remove_file(&partial);
            None
        }
    }
}

fn forget_thumbnails(shares: &[Share]) {
    let Ok(entries) = fs::read_dir(thumbnails()) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        let listed = path.file_stem().is_some_and(|stem| {
            shares
                .iter()
                .any(|share| share.id == stem.to_string_lossy())
        });
        if !listed {
            let _ = fs::remove_file(path);
        }
    }
}

pub async fn rename(request: Rename) -> Result<library::Clip, CommandError> {
    let token = session::required().await?;
    let share = blocking(move || api::rename(&token, &request.id, request.title.trim())).await?;
    Ok(tokio::task::spawn_blocking(move || remote(&share).clip())
        .await
        .expect("thumbnails don't panic"))
}

pub async fn remove(request: Remove) -> Result<(), CommandError> {
    let token = session::required().await?;
    Ok(blocking(move || {
        api::remove(&token, &request.id)?;
        library::forget_upload(&request.id);
        Ok(())
    })
    .await?)
}

pub async fn share(request: ShareClip) -> Result<Share, CommandError> {
    let token = session::required().await?;
    let path = PathBuf::from(request.path);
    if path.extension().is_none_or(|extension| extension != "mp4") {
        return Err(CommandError::new("Only MP4 clips can be shared"));
    }
    let clip = request.clip.map_or_else(|| path.clone(), PathBuf::from);
    tokio::task::spawn_blocking(move || {
        let share = upload(&token, &path, &clip, request.days);
        if path.starts_with(library::export::scratch())
            && let Err(error) = fs::remove_file(&path)
        {
            eprintln!("Couldn't clean up an upload: {error}");
        }
        let share = share?;
        if let Err(error) = library::uploaded(&clip, share.upload()) {
            eprintln!("Couldn't remember the clip's link: {}", error.message);
        }
        Ok(share)
    })
    .await
    .expect("uploads don't panic")
}

fn unreadable(error: std::io::Error) -> CommandError {
    CommandError::new(format!("Couldn't read the clip: {error}"))
}

fn upload(token: &str, path: &Path, clip: &Path, days: Option<u32>) -> Result<Share, CommandError> {
    let source = library::source(clip);
    let thumbnail = source
        .thumbnail
        .ok_or_else(|| CommandError::new("This clip has no thumbnail yet"))
        .and_then(|thumbnail| fs::read(thumbnail).map_err(unreadable))?;
    let probe = library::measure(path).map_err(unreadable)?;
    let size = fs::metadata(path).map_err(unreadable)?.len();
    let upload = api::create(
        token,
        &NewShare {
            title: source.name,
            game: source.game.as_ref().map(|game| game.name.clone()),
            game_id: source.game.map(|game| game.id),
            recorded_at: source.recorded_at as u64,
            size,
            duration: probe.duration,
            width: probe.width,
            height: probe.height,
            days,
        },
    )?;
    let finish = || -> Result<Share, CommandError> {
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
