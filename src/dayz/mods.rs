use crate::dayz::server::Server;
use jiff::Timestamp;
use reqwest::IntoUrl;
use toasty::{Embed, Model};

#[derive(Debug, Clone, Model)]
pub struct Mod {
    /// Should be a workshop id
    #[key]
    pub id: u64,
    #[auto]
    pub created_at: Timestamp,
    #[auto]
    pub updated_at: Timestamp,

    #[default(false)]
    pub server_only: bool,

    pub display_name: String,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub thumbnail: Base64Image,
    pub file_size: u64,
    pub time_created: u64,
    pub time_updated: u64,

    #[index]
    pub server_id: u8,
    #[belongs_to(key = server_id, references = id)]
    pub server: toasty::Deferred<Server>,
}

impl Mod {
    pub fn display_name(&self) -> String {
        // placeholder untill we figure out fetching names
        self.id.to_string()
    }

    pub fn folder_name(&self) -> String {
        let pascal_case_name = self
            .display_name()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty())
            .map(|part| {
                let mut chars = part.chars();
                chars.next().map(|first| first.to_ascii_uppercase().to_string() + chars.as_str()).unwrap_or_default()
            })
            .collect::<String>();

        format!("@{pascal_case_name}")
    }
}

#[derive(Debug, Clone, Embed)]
pub struct Base64Image(String);

impl Base64Image {
    pub async fn from_url(url: impl IntoUrl) -> anyhow::Result<Self> {
        use base64::prelude::*;

        let body = reqwest::get(url).await?.bytes().await?;
        let encoded_value = BASE64_STANDARD.encode(body);
        Ok(Self(encoded_value))
    }

    pub fn into_src_data_url(self) -> String {
        format!("data:image/png;base64,{}", self.0)
    }
}
