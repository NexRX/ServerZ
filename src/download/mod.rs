mod depot_app;
mod http;

pub use depot_app::DepotAppDownload;
pub use http::HttpDownload;

use crate::db::db;
use derive_more::{Deref, DerefMut, Display, IsVariant};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash as _, Hasher as _},
    sync::Arc,
};
use toasty::{Embed, Model};
use tokio::{
    sync::{
        RwLock, broadcast,
        watch::{Receiver, Sender},
    },
    task::JoinHandle,
};
use topcoat::context::{Cx, context};

#[derive(Debug, Clone, Model)]
pub struct Download {
    #[key]
    pub id: DownloadPKey,
    #[auto]
    pub created_at: Timestamp,
    #[auto]
    pub updated_at: Timestamp,
    #[default(false)]
    pub is_downloaded: bool,
}

impl Download {
    #[allow(private_bounds)]
    pub async fn start(cx: &Cx, downloader: impl Downloader) -> anyhow::Result<()> {
        let observable_download = DownloadRegistry::cx(cx).get(cx, downloader.id()).await?;

        let result = downloader.start_unregistered(observable_download.read().await.sender().clone()).await;

        let mut download = observable_download.write().await;
        download.update().is_downloaded(result.is_ok()).exec(&mut db(cx)).await?;
        download.is_downloaded = result.is_ok();

        Ok(())
    }

    #[allow(private_bounds)]
    pub fn start_bg(cx: &Cx, downloader: impl Downloader + Sync + 'static) -> JoinHandle<anyhow::Result<()>> {
        let cx = cx.clone();
        tokio::spawn(async move { Download::start(&cx, downloader).await })
    }

    pub async fn subscribe(cx: &Cx, downloader: &impl DownloaderId) -> anyhow::Result<Receiver<DownloadEvent>> {
        Self::subscribe_by_id(cx, downloader.id()).await
    }

    pub async fn subscribe_by_id(cx: &Cx, id: DownloadId) -> anyhow::Result<Receiver<DownloadEvent>> {
        DownloadRegistry::cx(cx).subscribe(cx, id).await
    }
}

// ------ trait ------

pub trait DownloaderId: Send + Clone {
    fn id(&self) -> DownloadId;
    fn name(&self) -> String;
    fn has_extract_step(&self) -> bool;
}

trait Downloader: DownloaderId {
    fn start_unregistered(&self, sender: Sender<DownloadEvent>) -> impl Future<Output = anyhow::Result<()>> + Send;
}

#[derive(Debug)]
pub enum AnyReceiver<T> {
    Broadcast(broadcast::Receiver<T>),
    Watch(Receiver<T>, /* initial_pending */ bool),
}

impl<T: Clone> AnyReceiver<T> {
    pub async fn recv_latest(&mut self) -> Option<T> {
        match self {
            Self::Broadcast(receiver) => Self::broadcast_recv_latest(receiver).await,
            Self::Watch(receiver, initial_pending) => Self::watch_recv_latest(receiver, initial_pending).await,
        }
    }

    async fn broadcast_recv_latest(receiver: &mut broadcast::Receiver<T>) -> Option<T> {
        use broadcast::error::{RecvError, TryRecvError};

        let mut latest = loop {
            match receiver.recv().await {
                Ok(value) => break value,
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return None,
            }
        };

        loop {
            match receiver.try_recv() {
                Ok(value) => latest = value,
                Err(TryRecvError::Lagged(_)) => continue,
                Err(TryRecvError::Empty | TryRecvError::Closed) => return Some(latest),
            }
        }
    }

    async fn watch_recv_latest(receiver: &mut Receiver<T>, initial_pending: &mut bool) -> Option<T> {
        if *initial_pending {
            *initial_pending = false;
        } else {
            receiver.changed().await.ok()?;
        }
        Some((*receiver.borrow_and_update()).clone())
    }
}

impl<T> From<broadcast::Receiver<T>> for AnyReceiver<T> {
    fn from(receiver: broadcast::Receiver<T>) -> Self {
        Self::Broadcast(receiver)
    }
}

impl<T> From<Receiver<T>> for AnyReceiver<T> {
    fn from(receiver: Receiver<T>) -> Self {
        Self::Watch(receiver, true)
    }
}

// helper for thoses returning an id which isnt copyable
pub fn copyable_hash(name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

// ------ Indentifiers ------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, IsVariant, Embed, Serialize, Deserialize, Display)]
pub enum DownloadId {
    #[display("Depot")]
    Depot,
    #[display("Depot App: {_0}")]
    DepotApp(u64),
    #[display("Depot Workshop: {_0}")]
    DepotWorkshop(u64),
    #[display("Http: {_0}")]
    Http(u64),
}

impl DownloadId {
    pub fn app(app_id: u64, target: &str) -> Self {
        DownloadId::DepotApp(copyable_hash(&format!("{}:{}", app_id, target)))
    }

    pub fn workshop(workshop_id: u64, target: &str) -> Self {
        DownloadId::DepotWorkshop(copyable_hash(&format!("{}:{}", workshop_id, target)))
    }

    pub fn http(url: &str, target: &str) -> Self {
        DownloadId::Http(copyable_hash(&format!("{}:{}", url, target)))
    }

    pub fn to_pkey(self) -> DownloadPKey {
        self.into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Embed, Serialize, Deserialize, Display)]
pub struct DownloadPKey(String);

impl From<DownloadId> for DownloadPKey {
    fn from(value: DownloadId) -> Self {
        Self(value.to_string())
    }
}

// ------ Observability ------

#[derive(Debug, Clone, Deref, DerefMut)]
pub struct ObservableDownload(
    #[deref]
    #[deref_mut]
    Download,
    Sender<DownloadEvent>,
);

impl ObservableDownload {
    fn sender(&self) -> &Sender<DownloadEvent> {
        &self.1
    }

    fn subscribe(&self) -> Receiver<DownloadEvent> {
        self.1.subscribe()
    }
}

#[derive(Debug, Default)]
pub struct DownloadRegistry(tokio::sync::Mutex<HashMap<DownloadId, Arc<RwLock<ObservableDownload>>>>);

impl DownloadRegistry {
    pub fn cx(cx: &Cx) -> &Self {
        context(cx)
    }

    pub async fn get(&self, cx: &Cx, id: DownloadId) -> anyhow::Result<Arc<RwLock<ObservableDownload>>> {
        let mut jobs = self.0.lock().await;
        if let Some(download) = jobs.get(&id) {
            return Ok(download.clone());
        }

        let download = Self::new_entry(cx, id).await?;
        jobs.insert(id, download.clone());
        Ok(download)
    }

    pub async fn subscribe(&self, cx: &Cx, id: DownloadId) -> anyhow::Result<Receiver<DownloadEvent>> {
        let mut jobs = self.0.lock().await;
        if let Some(download) = jobs.get(&id) {
            return Ok(download.read().await.subscribe());
        }

        let download = Self::new_entry(cx, id).await?;
        let receiver = download.read().await.subscribe();
        jobs.insert(id, download);
        Ok(receiver)
    }

    async fn new_entry(cx: &Cx, id: impl Into<DownloadPKey>) -> anyhow::Result<Arc<RwLock<ObservableDownload>>> {
        let id = id.into();

        let download = match Download::get_by_id(&mut db(cx), id.clone()).await {
            Ok(value) => Ok(value),
            Err(err) if err.is_record_not_found() => toasty::create!(Download { id }).exec(&mut db(cx)).await,
            Err(err) => Err(err),
        }?;

        let sender = Sender::new(DownloadEvent::Uninitialized);

        Ok(Arc::new(RwLock::new(ObservableDownload(download, sender))))
    }
}

// ------ Events ------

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

#[cfg(test)]
mod tests {
    use super::AnyReceiver;
    use futures_util::FutureExt as _;
    use tokio::sync::{broadcast, watch};

    #[tokio::test]
    async fn watch_returns_current_value_then_waits_for_updates() {
        let sender = watch::Sender::new(0);
        sender.send_replace(1);
        let mut receiver = AnyReceiver::from(sender.subscribe());
        assert_eq!(receiver.recv_latest().now_or_never(), Some(Some(1)));
        assert!(receiver.recv_latest().now_or_never().is_none());

        let mut updates_only = AnyReceiver::Watch(sender.subscribe(), false);
        assert!(updates_only.recv_latest().now_or_never().is_none());

        sender.send_replace(2);
        sender.send_replace(3);
        assert_eq!(receiver.recv_latest().now_or_never(), Some(Some(3)));
        assert_eq!(updates_only.recv_latest().now_or_never(), Some(Some(3)));
        assert!(receiver.recv_latest().now_or_never().is_none());

        drop(sender);
        assert_eq!(receiver.recv_latest().now_or_never(), Some(None));
    }

    #[tokio::test]
    async fn broadcast_skips_lag_and_returns_the_latest_queued_value() {
        let (sender, receiver) = broadcast::channel(2);
        let mut receiver = AnyReceiver::from(receiver);
        assert!(receiver.recv_latest().now_or_never().is_none());

        for value in 1..=3 {
            sender.send(value).unwrap();
        }
        drop(sender);

        assert_eq!(receiver.recv_latest().now_or_never(), Some(Some(3)));
        assert_eq!(receiver.recv_latest().now_or_never(), Some(None));
    }
}
