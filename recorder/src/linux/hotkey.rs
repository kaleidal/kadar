use anyhow::Result;
use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use futures_util::StreamExt;

use super::service::Service;

const SAVE_CLIP: &str = "save-clip";

pub async fn listen(service: Service) -> Result<()> {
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
        match service.save().await {
            Ok(path) => println!("Saved {}", path.display()),
            Err(error) => eprintln!("Couldn't save a clip: {error:#}"),
        }
    }
    Ok(())
}
