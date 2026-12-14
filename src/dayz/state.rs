use crate::{
    db::Singleton,
    download::{Download, DownloadEvent, DownloaderId as _},
    steam::Steam,
};
use anyhow::bail;
use derive_more::IsVariant;
use toasty::Db;
use tokio::sync::watch;
use tracing::instrument;

#[derive(Debug, Eq, PartialEq, PartialOrd, Ord, IsVariant, Copy, Clone)]
pub enum Lifecycle {
    Uninstalled,
    Installing,
    InstallFailed,
    Crashed,
    Stopped,
    Starting,
    Started,
}

#[derive(Debug, Clone)]
pub struct DayZRuntimeState {
    pub lifecycle: watch::Sender<Lifecycle>,
    pub install_events: watch::Sender<DownloadEvent>,
}

impl DayZRuntimeState {
    #[instrument(level = "debug", skip_all, ret, err)]
    pub async fn new(db: &mut Db) -> anyhow::Result<Self> {
        let lifecycle = match Steam::get(db).await {
            Ok(steam) => {
                Download::get_by_id(db, steam.download_app(super::SERVER_APPID, super::SERVER_PATH).id().to_pkey())
                    .await
                    .map(|v| match v.is_downloaded {
                        true => Lifecycle::Stopped,
                        false => Lifecycle::Uninstalled,
                    })?
            }
            Err(err) if err.is_record_not_found() => Lifecycle::Uninstalled,
            Err(err) => bail!(err),
        };

        Ok(Self { lifecycle: watch::Sender::new(lifecycle), install_events: watch::Sender::default() })
    }
}
