mod depot_app;
mod http;

use anyhow::anyhow;
pub use depot_app::*;
pub use http::*;

use crate::db::db;
use derive_more::{Display, IsVariant};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Debug;
use std::future::Future;
use toasty::{Db, Embed, Model};
use tokio::sync::{broadcast, watch};
use topcoat::context::Cx;

pub trait Downloader: Send {
    fn id(&self) -> DownloadId;
    fn subscribe(&self) -> AnyReceiver<DownloadEvent>;
    fn start_bg(&self, cx: &Cx);
    fn has_extract_step(&self) -> bool;
    fn name(&self) -> String;

    fn record(&self, cx: &Cx) -> impl Future<Output = toasty::Result<Download>> + Send {
        let id = self.id();
        async move { Download::get_or_create(cx, id).await }
    }

    fn record_db(&self, db: &mut Db) -> impl Future<Output = toasty::Result<Download>> + Send {
        let id = self.id();
        async move { Download::get_or_create_db(db, id).await }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, IsVariant, Embed, Serialize, Deserialize, Display)]
pub enum DownloadId {
    Depot,
    DepotApp { app_id: u32 },
    DepotWorkshop { workshop_id: u64 },
    Http { hash: u64 },
}

impl From<DownloadId> for AnySender<DownloadEvent> {
    fn from(value: DownloadId) -> Self {
        match value {
            DownloadId::Depot => AnySender::new_watch(DownloadEvent::Uninitialized),
            DownloadId::DepotApp { .. } => AnySender::new_watch(DownloadEvent::Uninitialized),
            DownloadId::DepotWorkshop { .. } => AnySender::new_watch(DownloadEvent::Uninitialized),
            DownloadId::Http { .. } => AnySender::new_watch(DownloadEvent::Uninitialized),
        }
    }
}

#[derive(Debug, Clone, Default, IsVariant)]
pub enum DownloadEvent {
    #[default]
    Uninitialized,
    Failed {
        message: String,
    },
    Downloading {
        percent: f32,
        downloaded_bytes: Option<u64>,
        downloaded_bytes_total: Option<u64>,
        current_file: String,
        #[allow(unused)]
        has_extract_step: bool,
    },
    Extracting {
        percent: f32,
        downloaded_bytes_total: Option<u64>,
    },
    Completed {
        downloaded_bytes_total: Option<u64>,
    },
}

#[allow(unused)]
#[derive(Debug, Clone)]
pub struct DownloadEventSnapshot {
    pub failed: Option<String>,
    pub uninitialized: bool,
    pub downloading: Option<String>,
    pub extracting: bool,
    pub completed: bool,
    pub percent: f32,
    pub has_extract_step: bool,
    pub downloaded_bytes: Option<u64>,
    pub downloaded_bytes_total: Option<u64>,
}

impl From<DownloadEvent> for DownloadEventSnapshot {
    fn from(value: DownloadEvent) -> Self {
        match value {
            DownloadEvent::Uninitialized => DownloadEventSnapshot::default(),
            DownloadEvent::Failed { message } => DownloadEventSnapshot { failed: Some(message), ..Default::default() },
            DownloadEvent::Downloading {
                current_file,
                percent,
                downloaded_bytes,
                downloaded_bytes_total,
                has_extract_step,
                ..
            } => DownloadEventSnapshot {
                downloading: Some(current_file),
                percent,
                downloaded_bytes,
                downloaded_bytes_total,
                has_extract_step,
                ..Default::default()
            },
            DownloadEvent::Extracting { percent, downloaded_bytes_total } => DownloadEventSnapshot {
                extracting: true,
                percent,
                downloaded_bytes: downloaded_bytes_total,
                downloaded_bytes_total,
                has_extract_step: true,
                ..Default::default()
            },
            DownloadEvent::Completed { downloaded_bytes_total } => DownloadEventSnapshot {
                completed: true,
                percent: 100f32,
                downloaded_bytes: downloaded_bytes_total,
                downloaded_bytes_total,
                ..Default::default()
            },
        }
    }
}

impl Default for DownloadEventSnapshot {
    fn default() -> Self {
        Self {
            failed: None,
            uninitialized: true,
            downloading: None,
            extracting: false,
            completed: false,
            percent: 0f32,
            has_extract_step: false,
            downloaded_bytes: None,
            downloaded_bytes_total: None,
        }
    }
}

#[derive(Clone, Debug, Embed)]
pub struct DownloadKey(String);

impl From<DownloadId> for DownloadKey {
    fn from(value: DownloadId) -> Self {
        DownloadKey(value.to_string())
    }
}

#[derive(Debug, Clone, Model)]
pub struct Download {
    #[key]
    pub id: DownloadKey,
    #[auto]
    pub created_at: Timestamp,
    #[auto]
    pub updated_at: Timestamp,
    #[default(false)]
    pub is_downloaded: bool,
}

impl Download {
    pub async fn get_or_create_db(db: &mut Db, id: impl Into<DownloadKey>) -> toasty::Result<Self> {
        let id = id.into();
        match Self::get_by_id(db, id.clone()).await {
            Ok(value) => Ok(value),
            Err(err) if err.is_record_not_found() => toasty::create!(Download { id }).exec(db).await,
            Err(err) => Err(err),
        }
    }

    pub async fn get_or_create(cx: &Cx, id: impl Into<DownloadKey>) -> toasty::Result<Self> {
        Self::get_or_create_db(&mut db(cx), id).await
    }

    pub async fn register_download(cx: &Cx, id: impl Into<DownloadKey>, is_downloaded: bool) -> toasty::Result<()> {
        Self::get_or_create(cx, id).await?.update().is_downloaded(is_downloaded).exec(&mut db(cx)).await
    }
}

#[derive(Debug)]
pub enum AnyReceiver<T: Debug> {
    Broadcast(broadcast::Receiver<T>),
    Watch(watch::Receiver<T>, /* initial_pending */ bool),
}

impl<T: Debug + Clone> AnyReceiver<T> {
    #[tracing::instrument(level = "trace", skip_all, ret)]
    pub async fn recv_latest(&mut self) -> Option<T> {
        match self {
            AnyReceiver::Broadcast(broadcast) => Self::broadcast_recv_latest(broadcast).await,
            AnyReceiver::Watch(watch, initial_pending) => Self::watch_recv_latest(watch, initial_pending).await,
        }
    }

    async fn broadcast_recv_latest(broadcast: &mut broadcast::Receiver<T>) -> Option<T> {
        use tokio::sync::broadcast::error::{RecvError, TryRecvError};

        let mut latest = loop {
            match broadcast.recv().await {
                Ok(event) => break event,
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return None,
            }
        };

        loop {
            match broadcast.try_recv() {
                Ok(event) => latest = event,
                Err(TryRecvError::Lagged(_)) => continue,
                Err(TryRecvError::Empty | TryRecvError::Closed) => return Some(latest),
            }
        }
    }

    async fn watch_recv_latest(watch: &mut watch::Receiver<T>, initial_pending: &mut bool) -> Option<T> {
        if *initial_pending {
            *initial_pending = false;
            return Some(watch.borrow_and_update().clone());
        }

        watch.changed().await.ok()?;
        Some((*watch.borrow_and_update()).clone())
    }
}

impl<T: Debug> From<broadcast::Receiver<T>> for AnyReceiver<T> {
    fn from(value: broadcast::Receiver<T>) -> Self {
        Self::Broadcast(value)
    }
}

impl<T: Debug> From<watch::Receiver<T>> for AnyReceiver<T> {
    fn from(value: watch::Receiver<T>) -> Self {
        Self::Watch(value, true)
    }
}

#[derive(Debug, Clone)]
pub enum AnySender<T> {
    Broadcast(broadcast::Sender<T>),
    Watch(watch::Sender<T>),
}

impl<T: Debug + Clone> AnySender<T> {
    pub fn new_broadcast() -> Self {
        Self::Broadcast(broadcast::Sender::new(crate::STD_EVENT_BUFFER))
    }

    pub fn new_watch(init: T) -> Self {
        Self::Watch(watch::Sender::new(init))
    }
}

impl<T: Debug + Clone> AnySender<T> {
    pub fn subscribe(&self) -> AnyReceiver<T> {
        match self {
            Self::Broadcast(tx) => AnyReceiver::Broadcast(tx.subscribe()),
            Self::Watch(tx) => AnyReceiver::Watch(tx.subscribe(), true),
        }
    }

    pub fn publish(&self, value: T) -> anyhow::Result<()> {
        match self {
            Self::Broadcast(tx) => {
                tx.send(value).map(|_| ()).map_err(|err| anyhow!("Failed to broadcast a event: {err:?}"))
            }
            Self::Watch(tx) => {
                tx.send_replace(value);
                Ok(())
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct DownloadJobs(tokio::sync::Mutex<HashMap<DownloadId, AnySender<DownloadEvent>>>);

impl DownloadJobs {
    pub async fn start(&self, id: DownloadId) -> AnySender<DownloadEvent> {
        let mut jobs = self.0.lock().await;
        jobs.entry(id).or_insert_with(|| AnySender::from(id)).clone()
    }

    pub async fn subscribe(&self, id: DownloadId) -> AnyReceiver<DownloadEvent> {
        let mut jobs = self.0.lock().await;
        jobs.entry(id).or_insert_with(|| AnySender::from(id)).subscribe()
    }
}

#[allow(dead_code)]
pub fn readable_bytes(current: f32, total: f32, bits: bool) -> String {
    const BYTE_UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    const BIT_UNITS: [&str; 6] = ["b", "Kb", "Mb", "Gb", "Tb", "Pb"];

    let units = if bits { BIT_UNITS } else { BYTE_UNITS };
    let (current, total) = if bits { (current * 8f32, total * 8f32) } else { (current, total) };

    let mut size = total as f64;
    let mut unit = 0;
    while size >= 1000.0 && unit < units.len() - 1 {
        size /= 1000.0;
        unit += 1;
    }

    let divisor = 1000f64.powi(unit as i32);
    let current_scaled = current as f64 / divisor;
    let total_scaled = total as f64 / divisor;

    if unit == 0 {
        format!("{} of {} {}", current, total, units[unit])
    } else {
        format!("{:.2} of {:.2} {}", current_scaled, total_scaled, units[unit])
    }
}
