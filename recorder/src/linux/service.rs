use std::path::PathBuf;

use anyhow::Result;
use zbus::{connection, fdo, interface, object_server::SignalEmitter};

use crate::clip::Clips;

const NAME: &str = "al.kaleid.Kadar.Recorder";
const PATH: &str = "/al/kaleid/Kadar/Recorder";

struct Recorder(Clips);

impl Recorder {
    async fn save(&self, emitter: &SignalEmitter<'_>) -> Result<PathBuf> {
        let path = self.0.save().await?;
        Self::clip_saved(emitter, &path.to_string_lossy()).await?;
        Ok(path)
    }
}

#[interface(name = "al.kaleid.Kadar.Recorder")]
impl Recorder {
    async fn save_clip(
        &self,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<String> {
        let path = self
            .save(&emitter)
            .await
            .map_err(|error| fdo::Error::Failed(format!("{error:#}")))?;
        Ok(path.to_string_lossy().into_owned())
    }

    #[zbus(signal)]
    async fn clip_saved(emitter: &SignalEmitter<'_>, path: &str) -> zbus::Result<()>;
}

#[derive(Clone)]
pub struct Service(zbus::Connection);

impl Service {
    pub async fn start(clips: Clips) -> Result<Self> {
        let connection = connection::Builder::session()?
            .name(NAME)?
            .serve_at(PATH, Recorder(clips))?
            .build()
            .await?;
        Ok(Self(connection))
    }

    pub async fn save(&self) -> Result<PathBuf> {
        let recorder = self
            .0
            .object_server()
            .interface::<_, Recorder>(PATH)
            .await?;
        let path = recorder.get().await.save(recorder.signal_emitter()).await?;
        Ok(path)
    }
}
