mod depot_app;
mod http;

pub use depot_app::*;
pub use http::*;

use derive_more::{Display, IsVariant};
use jiff::Timestamp;
use std::{future::Future, sync::Arc};
use toasty::Model;
use tokio::sync::broadcast::Receiver;
use topcoat::context::Cx;

use crate::db::db;

pub trait Downloader: Send {
    fn id(&self) -> String;
    fn subscribe(&self) -> Receiver<DownloadEvent>;
    fn start_bg(&self, cx: &Cx);
    fn has_extract_step(&self) -> bool;
    fn name(&self) -> String;

    fn record(&self, cx: &Cx) -> impl Future<Output = toasty::Result<Download>> + Send {
        let id = self.id();
        async move { Download::get_or_create(cx, &id).await }
    }
}

#[derive(Debug, Clone, Display, IsVariant)]
pub enum DownloadEvent {
    #[display("Failed download '{name}': {message}")]
    Failed { name: Arc<str>, message: String },
    #[display("Downloading '{name}', ({current} out of {total} bytes)")]
    Downloading { name: Arc<str>, current_file: Arc<str>, has_extract_step: bool, current: f32, total: f32 },
    #[display("Extracting '{name}', ({current} out of {total} bytes)")]
    Extracting { name: Arc<str>, current: f32, total: f32 },
    #[display("Completed '{name}' ({total} bytes)")]
    Completed { name: Arc<str>, total: f32 },
}

#[derive(Debug, Clone, Model)]
pub struct Download {
    #[key]
    pub id: String,
    #[auto]
    pub created_at: Timestamp,
    #[auto]
    pub updated_at: Timestamp,
    #[default(false)]
    pub is_downloaded: bool,
}

impl Download {
    pub async fn get_or_create(cx: &Cx, id: &str) -> toasty::Result<Self> {
        match Self::get_by_id(&mut db(cx), id).await {
            Ok(value) => Ok(value),
            Err(err) if err.is_record_not_found() => {
                toasty::create!(Download { id: id.to_owned() }).exec(&mut db(cx)).await
            }
            Err(err) => Err(err),
        }
    }

    pub async fn register_download(cx: &Cx, id: &str, is_downloaded: bool) -> toasty::Result<()> {
        Self::get_or_create(cx, id).await?.update().is_downloaded(is_downloaded).exec(&mut db(cx)).await
    }
}
