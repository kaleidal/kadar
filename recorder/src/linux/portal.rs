use std::{fs, path::Path};

use anyhow::{Context, Result};
use ashpd::desktop::{
    PersistMode, Session,
    screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType},
};

use super::stream::Source;

const RESTORE_TOKEN: &str = "screen";

pub struct Screen(Session<Screencast>);

impl Screen {
    pub async fn share(state: &Path) -> Result<(Self, Source)> {
        let token_path = state.join(RESTORE_TOKEN);
        let token = fs::read_to_string(&token_path).ok();
        let portal = Screencast::new().await?;
        let session = portal.create_session(Default::default()).await?;
        portal
            .select_sources(
                &session,
                SelectSourcesOptions::default()
                    .set_cursor_mode(CursorMode::EMBEDDED)
                    .set_sources(SourceType::MONITOR)
                    .set_multiple(false)
                    .set_persist_mode(PersistMode::ExplicitlyRevoked)
                    .set_restore_token(token.as_deref()),
            )
            .await?
            .response()?;
        let streams = portal
            .start(&session, None, Default::default())
            .await?
            .response()
            .context("the screen wasn't shared")?;
        if let Some(token) = streams.restore_token() {
            fs::create_dir_all(state)?;
            fs::write(&token_path, token)?;
        }
        let node = streams
            .streams()
            .first()
            .context("the portal shared no screen")?
            .pipe_wire_node_id();
        let remote = portal
            .open_pipe_wire_remote(&session, Default::default())
            .await?;
        Ok((Self(session), Source { remote, node }))
    }

    pub async fn stop(self) -> Result<()> {
        Ok(self.0.close().await?)
    }
}
