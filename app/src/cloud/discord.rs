use std::{net::Ipv4Addr, time::Duration};

use sabine::prelude::*;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use super::api::BASE;

const PATIENCE: Duration = Duration::from_secs(10 * 60);
const REQUEST_LIMIT: usize = 8 * 1024;

pub struct Pending {
    pub url: String,
    listener: TcpListener,
    state: String,
}

pub async fn listen() -> Result<Pending, CommandError> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .map_err(|error| CommandError::new(format!("Couldn't wait for Discord: {error}")))?;
    let port = listener
        .local_addr()
        .expect("a bound listener has an address")
        .port();
    let mut bytes = [0u8; 24];
    getrandom::fill(&mut bytes).expect("the system has randomness");
    let state: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(Pending {
        url: format!("{}/desktop/discord?port={port}&state={state}", *BASE),
        listener,
        state,
    })
}

impl Pending {
    pub async fn token(self) -> Result<String, CommandError> {
        tokio::time::timeout(PATIENCE, self.accept())
            .await
            .unwrap_or_else(|_| Err(CommandError::new("Discord sign-in took too long")))
    }

    async fn accept(self) -> Result<String, CommandError> {
        loop {
            let Ok((mut stream, _)) = self.listener.accept().await else {
                continue;
            };
            let Some(query) = query(&mut stream).await else {
                continue;
            };
            let value = |name: &str| {
                query
                    .split('&')
                    .filter_map(|pair| pair.split_once('='))
                    .find_map(|(key, value)| (key == name).then_some(value))
            };
            if value("state") != Some(self.state.as_str()) {
                continue;
            }
            let token = value("token").map(str::to_owned);
            let page = if token.is_some() {
                "signed-in"
            } else {
                "not-signed-in"
            };
            let reply = format!(
                "HTTP/1.1 302 Found\r\nLocation: {}/{page}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                *BASE
            );
            let _ = stream.write_all(reply.as_bytes()).await;
            return token.ok_or_else(|| CommandError::new("Discord didn't sign you in"));
        }
    }
}

async fn query(stream: &mut TcpStream) -> Option<String> {
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    while !request.windows(4).any(|window| window == b"\r\n\r\n") && request.len() < REQUEST_LIMIT {
        let read = stream
            .read(&mut chunk)
            .await
            .ok()
            .filter(|read| *read > 0)?;
        request.extend_from_slice(&chunk[..read]);
    }
    let line = std::str::from_utf8(&request).ok()?.lines().next()?;
    let target = line.strip_prefix("GET ")?.split(' ').next()?;
    Some(target.split_once('?')?.1.to_owned())
}
