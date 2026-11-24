use anyhow::Result;
use zbus::{connection, fdo, interface};

use crate::clip::Clips;

const NAME: &str = "al.kaleid.Kadar.Recorder";
const PATH: &str = "/al/kaleid/Kadar/Recorder";

struct Recorder(Clips);

#[interface(name = "al.kaleid.Kadar.Recorder")]
impl Recorder {
    async fn save_clip(&self) -> fdo::Result<String> {
        let path = self
            .0
            .save()
            .await
            .map_err(|error| fdo::Error::Failed(format!("{error:#}")))?;
        Ok(path.to_string_lossy().into_owned())
    }
}

pub async fn serve(clips: Clips) -> Result<zbus::Connection> {
    Ok(connection::Builder::session()?
        .name(NAME)?
        .serve_at(PATH, Recorder(clips))?
        .build()
        .await?)
}
