use std::sync::LazyLock;

use sabine::prelude::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::json;
use ureq::{Agent, RequestBuilder, http::Response, typestate::WithBody};

use super::types::{Account, NewShare, Part, Share, Upload};

pub static BASE: LazyLock<String> = LazyLock::new(|| {
    std::env::var("KADAR_CLOUD").unwrap_or_else(|_| "https://kadar.kaleid.al".into())
});

pub static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .http_status_as_error(false)
        .user_agent(concat!("Kadar/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
});

pub struct Failure {
    pub status: u16,
    pub message: String,
}

impl From<Failure> for CommandError {
    fn from(failure: Failure) -> Self {
        CommandError::new(failure.message)
    }
}

#[derive(Deserialize)]
struct Problem {
    message: String,
}

#[derive(Deserialize)]
struct Token {
    token: String,
}

#[derive(Deserialize)]
struct Verified {
    session: Token,
}

#[derive(Deserialize)]
struct Link {
    url: String,
}

fn url(path: &str) -> String {
    format!("{}{path}", *BASE)
}

pub fn unreachable(error: ureq::Error) -> Failure {
    Failure {
        status: 0,
        message: format!("Couldn't reach Kadar: {error}"),
    }
}

type Answer = Result<Response<ureq::Body>, ureq::Error>;

pub fn check(answer: Answer) -> Result<Response<ureq::Body>, Failure> {
    let mut response = answer.map_err(unreachable)?;
    if response.status().is_success() {
        return Ok(response);
    }
    let status = response.status().as_u16();
    let message = response
        .body_mut()
        .read_json::<Problem>()
        .map(|problem| problem.message)
        .unwrap_or_else(|_| format!("Kadar answered with {status}"));
    Err(Failure { status, message })
}

fn read<T: DeserializeOwned>(answer: Answer) -> Result<T, Failure> {
    check(answer)?.body_mut().read_json().map_err(unreachable)
}

fn done(answer: Answer) -> Result<(), Failure> {
    check(answer).map(drop)
}

fn signed(request: RequestBuilder<WithBody>, token: &str) -> RequestBuilder<WithBody> {
    request.header("authorization", format!("Bearer {token}"))
}

fn post<T: DeserializeOwned>(
    path: &str,
    token: Option<&str>,
    body: impl Serialize,
) -> Result<T, Failure> {
    let request = AGENT.post(url(path));
    let request = match token {
        Some(token) => signed(request, token),
        None => request,
    };
    read(request.send_json(body))
}

pub fn sign_in(email: &str, password: &str) -> Result<String, Failure> {
    let body = json!({ "email": email, "password": password });
    post::<Token>("/api/auth/sign-in/email", None, body).map(|token| token.token)
}

pub fn sign_up(name: &str, email: &str, password: &str) -> Result<String, Failure> {
    let body = json!({ "name": name, "email": email, "password": password });
    post::<Token>("/api/auth/sign-up/email", None, body).map(|token| token.token)
}

pub fn redeem(one_time: &str) -> Result<String, Failure> {
    post::<Verified>(
        "/api/auth/one-time-token/verify",
        None,
        json!({ "token": one_time }),
    )
    .map(|verified| verified.session.token)
}

pub fn sign_out(token: &str) -> Result<(), Failure> {
    done(signed(AGENT.post(url("/api/auth/sign-out")), token).send_json(json!({})))
}

pub fn delete_account(token: &str) -> Result<(), Failure> {
    done(
        AGENT
            .delete(url("/api/account"))
            .header("authorization", format!("Bearer {token}"))
            .call(),
    )
}

pub fn checkout(token: &str) -> Result<String, Failure> {
    post::<Link>("/api/account/upgrade", Some(token), json!({})).map(|link| link.url)
}

pub fn account(token: &str) -> Result<Account, Failure> {
    read(
        AGENT
            .get(url("/api/account"))
            .header("authorization", format!("Bearer {token}"))
            .call(),
    )
}

pub fn shares(token: &str) -> Result<Vec<Share>, Failure> {
    read(
        AGENT
            .get(url("/api/shares"))
            .header("authorization", format!("Bearer {token}"))
            .call(),
    )
}

/// Streams one of a share's public files, such as its video or thumbnail.
pub fn download(address: &str, to: &mut impl std::io::Write) -> Result<(), Failure> {
    let mut response = check(AGENT.get(address).call())?;
    std::io::copy(&mut response.body_mut().as_reader(), to)
        .map(drop)
        .map_err(|error| Failure {
            status: 0,
            message: format!("Couldn't download the clip: {error}"),
        })
}

pub fn create(token: &str, share: &NewShare) -> Result<Upload, Failure> {
    post("/api/shares", Some(token), share)
}

pub fn thumbnail(token: &str, id: &str, image: &[u8]) -> Result<(), Failure> {
    done(
        signed(
            AGENT.put(url(&format!("/api/shares/{id}/thumbnail"))),
            token,
        )
        .content_type("image/jpeg")
        .send(image),
    )
}

pub fn complete(token: &str, id: &str, parts: &[Part]) -> Result<Share, Failure> {
    post(
        &format!("/api/shares/{id}/complete"),
        Some(token),
        json!({ "parts": parts }),
    )
}

pub fn rename(token: &str, id: &str, title: &str) -> Result<Share, Failure> {
    read(
        signed(AGENT.patch(url(&format!("/api/shares/{id}"))), token)
            .send_json(json!({ "title": title })),
    )
}

pub fn remove(token: &str, id: &str) -> Result<(), Failure> {
    done(
        AGENT
            .delete(url(&format!("/api/shares/{id}")))
            .header("authorization", format!("Bearer {token}"))
            .call(),
    )
}
