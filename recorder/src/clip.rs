use std::{
    fs::{self, File},
    io::BufWriter,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use muxide::api::{MuxerBuilder, VideoCodec};

use crate::{
    encode::{Packet, Settings},
    replay::Replay,
};

#[derive(Clone)]
pub struct Clips {
    pub replay: Arc<Mutex<Replay>>,
    pub folder: PathBuf,
    pub length: Duration,
}

impl Clips {
    pub async fn save(&self) -> Result<PathBuf> {
        let (track, packets) = self
            .replay
            .lock()
            .expect("replay buffer is poisoned")
            .last(self.length)
            .context("nothing has been recorded yet")?;
        let path = self.folder.join(name());
        tokio::task::spawn_blocking(move || write(&path, track, &packets).map(|()| path)).await?
    }
}

fn name() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock is before 1970")
        .as_secs();
    format!("Clip {seconds}.mp4")
}

fn write(path: &Path, track: Settings, packets: &[Packet]) -> Result<()> {
    fs::create_dir_all(path.parent().expect("clip path has a folder"))?;
    let partial = path.with_extension("mp4.part");
    let file = BufWriter::new(File::create(&partial)?);
    let mut muxer = MuxerBuilder::new(file)
        .video(
            VideoCodec::H265,
            track.width,
            track.height,
            f64::from(track.framerate),
        )
        .with_fast_start(true)
        .build()?;
    let start = packets[0].pts;
    for packet in packets {
        muxer.write_video(
            (packet.pts - start).as_secs_f64(),
            &packet.data,
            packet.keyframe,
        )?;
    }
    muxer.finish()?;
    fs::rename(&partial, path)?;
    Ok(())
}
