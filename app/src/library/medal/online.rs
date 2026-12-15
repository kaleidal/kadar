//! Downloads the clips that only live on medal.tv. Medal's signed links run
//! out after a few hours and Medal renews only the ones it has shown lately,
//! so an expired link is renewed from the clip's share page, which carries a
//! fresh one for the same file.

use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    sync::{LazyLock, atomic::Ordering},
    time::{Duration, Instant, SystemTime},
};

use sabine::prelude::*;
use ureq::Agent;

use super::{
    database::{Row, number, text},
    import::{CANCEL, Destination, PARTIAL, Progress, name, settle, thumbnail_path},
};
use crate::library::{failed, preview, unique};

/// How long to wait for medal.tv to answer before giving up on a clip.
const PATIENCE: Duration = Duration::from_secs(30);

/// How long before a link runs out it's renewed rather than trusted.
const MARGIN: Duration = Duration::from_secs(10 * 60);

const PROGRESS_PACE: Duration = Duration::from_millis(120);

pub(super) enum Download {
    Done,
    Refused,
    Cancelled,
}

static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(PATIENCE))
        .timeout_recv_response(Some(PATIENCE))
        .user_agent(concat!("Kadar/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
});

/// Medal's own link to the clip, while it has a while left to run.
fn fresh_link(row: &Row) -> Option<String> {
    let expires = number(&row.metadata, "urlsExpireAt")?;
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?;
    (((now + MARGIN).as_millis() as f64) < expires)
        .then(|| online_link(row))
        .flatten()
}

pub(super) fn online_link(row: &Row) -> Option<String> {
    text(&row.metadata, "contentUrl").filter(|link| link.starts_with("https://"))
}

pub(super) fn share_page(row: &Row) -> Option<String> {
    text(&row.metadata, "contentShareUrl").filter(|link| link.starts_with("https://medal.tv/"))
}

/// A fresh link to the clip from its share page.
fn renewed_link(row: &Row) -> Result<Option<String>, CommandError> {
    let Some(page) = share_page(row) else {
        return Ok(None);
    };
    let response = AGENT
        .get(&page)
        .call()
        .map_err(|error| CommandError::new(format!("medal.tv didn't answer: {error}")))?;
    if response.status() != 200 {
        return Ok(None);
    }
    let html = response
        .into_body()
        .with_config()
        .limit(16 * 1024 * 1024)
        .read_to_string()
        .map_err(|error| CommandError::new(format!("Couldn't read the clip's page: {error}")))?;
    Ok(content_url(&html))
}

/// Finds the clip's video link in its share page, which embeds the clip as JSON.
fn content_url(html: &str) -> Option<String> {
    const KEY: &str = "\"contentUrl\":\"";
    let start = html.find(KEY)? + KEY.len();
    let end = start + html[start..].find('"')?;
    let link = html[start..end]
        .replace("\\u0026", "&")
        .replace("\\/", "/")
        .replace("&amp;", "&");
    link.starts_with("https://").then_some(link)
}

pub(super) fn download(
    row: &Row,
    destination: &Destination,
    progress: &Progress,
) -> Result<Download, CommandError> {
    let links = match fresh_link(row) {
        Some(link) => vec![link],
        None => renewed_link(row)?
            .into_iter()
            .chain(online_link(row))
            .collect(),
    };
    let Some(response) = links.iter().find_map(|link| {
        let response = AGENT.get(link).call().ok()?;
        (response.status() == 200).then_some(response)
    }) else {
        return Ok(Download::Refused);
    };
    let size = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|size| *size > 0);
    let to = unique(&destination.folder, &name(row));
    let partial = to.with_extension(PARTIAL);
    let finished = fetch(response.into_body().into_reader(), &partial, |received| {
        if let Some(size) = size {
            progress.tell((received as f64 / size as f64).min(1.0));
        }
    })
    .map_err(|error| failed("Couldn't download a Medal clip", error))?;
    if !finished {
        let _ = fs::remove_file(&partial);
        return Ok(Download::Cancelled);
    }
    fs::rename(&partial, &to).map_err(|error| failed("Couldn't save a Medal clip", error))?;
    if !fetch_thumbnail(row, &to) {
        let _ = preview::make_thumbnail(&to);
    }
    settle(row, &to, None, destination).map(|()| Download::Done)
}

/// Medal's thumbnail for the clip, kept only if it arrives whole.
fn fetch_thumbnail(row: &Row, clip: &Path) -> bool {
    let Some(link) =
        text(&row.metadata, "thumbnailUrl").filter(|link| link.starts_with("https://"))
    else {
        return false;
    };
    let Ok(response) = AGENT.get(&link).call() else {
        return false;
    };
    if response.status() != 200 {
        return false;
    }
    let thumbnail = thumbnail_path(clip);
    let partial = thumbnail.with_extension(format!("jpg.{PARTIAL}"));
    let whole = fetch(response.into_body().into_reader(), &partial, |_| {}).unwrap_or(false)
        && fs::metadata(&partial).is_ok_and(|metadata| metadata.len() > 0)
        && fs::rename(&partial, &thumbnail).is_ok();
    if !whole {
        let _ = fs::remove_file(&partial);
    }
    whole
}

/// Copies `from` into `to` until it ends, telling `received` how much has
/// arrived now and then, or stops early when the import is cancelled and says so.
fn fetch(mut from: impl Read, to: &Path, mut received: impl FnMut(u64)) -> io::Result<bool> {
    let mut file = io::BufWriter::new(fs::File::create(to)?);
    let mut buffer = vec![0; 256 * 1024];
    let mut total = 0;
    let mut told = Instant::now();
    loop {
        if CANCEL.load(Ordering::Relaxed) {
            return Ok(false);
        }
        let read = from.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        total += read as u64;
        if told.elapsed() > PROGRESS_PACE {
            received(total);
            told = Instant::now();
        }
    }
    file.flush()?;
    received(total);
    Ok(true)
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_the_link_in_a_share_page() {
        let html = r#"<script>{"contentId":"x","contentUrl":"https://cdn.medal.tv/mediac/a.mp4?auth=exp=1~hmac=2\u0026x=1","other":1}</script>"#;
        assert_eq!(
            super::content_url(html).as_deref(),
            Some("https://cdn.medal.tv/mediac/a.mp4?auth=exp=1~hmac=2&x=1")
        );
    }
}
