use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Plan {
    Free,
    Paid,
}

#[derive(Clone, Serialize, Deserialize, Type)]
pub struct Limits {
    storage: f64,
    upload: f64,
    seconds: f64,
    days: Option<u32>,
}

#[derive(Clone, Serialize, Deserialize, Type)]
pub struct Account {
    name: String,
    email: String,
    image: Option<String>,
    plan: Plan,
    used: f64,
    limits: Limits,
    /// What Kadar Plus allows, for comparing plans. Older servers leave it out.
    #[serde(default)]
    plus: Option<Limits>,
}

#[derive(Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Share {
    id: String,
    url: String,
    thumbnail: String,
    title: String,
    game: Option<String>,
    size: f64,
    duration: f64,
    width: u32,
    height: u32,
    created_at: f64,
    expires_at: Option<f64>,
}

#[derive(Serialize)]
pub struct NewShare {
    pub title: String,
    pub game: Option<String>,
    pub size: u64,
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    /// How many days the link lasts, or null for as long as the plan allows.
    pub days: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Upload {
    pub id: String,
    pub part_size: u64,
    pub parts: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub part_number: usize,
    pub etag: String,
}

#[derive(Clone, Serialize, Type)]
pub struct UploadProgress {
    pub id: String,
    pub path: String,
    pub sent: f64,
    pub total: f64,
}

#[derive(Clone, Serialize, Type)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum DiscordSignIn {
    SignedIn { account: Account },
    Failed { message: String },
}

impl Share {
    pub fn upload(&self) -> crate::library::Upload {
        crate::library::Upload {
            id: self.id.clone(),
            url: self.url.clone(),
            expires_at: self.expires_at,
        }
    }
}
