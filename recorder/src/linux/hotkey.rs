use anyhow::Result;
use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use futures_util::StreamExt;

use crate::clip::Clips;

const SAVE_CLIP: &str = "save-clip";

pub async fn listen(clips: Clips) -> Result<()> {
    let portal = GlobalShortcuts::new().await?;
    let session = portal.create_session(Default::default()).await?;
    let shortcut = NewShortcut::new(SAVE_CLIP, "Save a clip").preferred_trigger("F8");
    portal
        .bind_shortcuts(&session, &[shortcut], None, Default::default())
        .await?
        .response()?;
    let mut activations = portal.receive_activated().await?;
    while let Some(activation) = activations.next().await {
        if activation.shortcut_id() != SAVE_CLIP {
            continue;
        }
        match clips.save().await {
            Ok(path) => println!("Saved {}", path.display()),
            Err(error) => eprintln!("Couldn't save a clip: {error:#}"),
        }
    }
    Ok(())
}
