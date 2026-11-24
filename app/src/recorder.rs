use std::{
    path::Path,
    process::{Command, Stdio},
};

use futures_util::StreamExt;
use sabine::{BridgeEvent, BridgeEventEmitter, prelude::*};
use serde::{Deserialize, Serialize};
use specta::Type;
use tokio::sync::OnceCell;

use crate::library::{self, Clip};

pub const STATE: BridgeEvent<RecorderState> = BridgeEvent::new("recorder.state");
pub const SAVED: BridgeEvent<Clip> = BridgeEvent::new("recorder.saved");

#[derive(Clone, Copy, Serialize, Type)]
pub struct RecorderState {
    running: bool,
}

#[derive(Deserialize, Type)]
pub struct Request {}

#[zbus::proxy(
    interface = "al.kaleid.Kadar.Recorder",
    default_service = "al.kaleid.Kadar.Recorder",
    default_path = "/al/kaleid/Kadar/Recorder"
)]
trait Recorder {
    fn save_clip(&self) -> zbus::Result<String>;

    #[zbus(signal)]
    fn clip_saved(&self, path: String) -> zbus::Result<()>;
}

static PROXY: OnceCell<RecorderProxy<'static>> = OnceCell::const_new();

async fn proxy() -> zbus::Result<&'static RecorderProxy<'static>> {
    PROXY
        .get_or_try_init(|| async { RecorderProxy::new(&zbus::Connection::session().await?).await })
        .await
}

pub fn watch(events: BridgeEventEmitter) {
    sabine::async_runtime().spawn(async move {
        if let Err(error) = forward(&events).await {
            eprintln!("Lost the connection to the recorder: {error}");
        }
    });
}

async fn forward(events: &BridgeEventEmitter) -> zbus::Result<()> {
    let recorder = proxy().await?;
    let mut owners = recorder.inner().receive_owner_changed().await?;
    let mut saved = recorder.receive_clip_saved().await?;
    loop {
        tokio::select! {
            Some(owner) = owners.next() => {
                events.send(&STATE, &RecorderState { running: owner.is_some() });
            }
            Some(signal) = saved.next() => {
                match library::info(Path::new(&signal.args()?.path)) {
                    Ok(clip) => {
                        events.send(&SAVED, &clip);
                    }
                    Err(error) => eprintln!("Couldn't read a saved clip: {}", error.message),
                }
            }
            else => return Ok(()),
        }
    }
}

pub async fn state(_: Request) -> Result<RecorderState, BridgeError> {
    let recorder = proxy().await.map_err(unreachable)?;
    let bus = zbus::fdo::DBusProxy::new(recorder.inner().connection())
        .await
        .map_err(unreachable)?;
    let running = bus
        .name_has_owner(recorder.inner().destination().clone())
        .await
        .map_err(|error| unreachable(error.into()))?;
    Ok(RecorderState { running })
}

pub async fn save(_: Request) -> Result<(), BridgeError> {
    proxy()
        .await
        .map_err(unreachable)?
        .save_clip()
        .await
        .map_err(|error| match error {
            zbus::Error::MethodError(_, Some(message), _) => BridgeError::new(message),
            error => unreachable(error),
        })?;
    Ok(())
}

pub fn start(_: Request) -> Result<(), BridgeError> {
    let recorder = sabine::resource_path("recorder")
        .ok_or_else(|| BridgeError::new("The recorder isn't installed"))?;
    Command::new(recorder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| BridgeError::new(format!("Couldn't start the recorder: {error}")))?;
    Ok(())
}

fn unreachable(error: zbus::Error) -> BridgeError {
    BridgeError::new(format!("Couldn't reach the recorder: {error}"))
}
