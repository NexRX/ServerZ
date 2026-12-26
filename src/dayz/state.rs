use crate::{
    app::server::SteamWorkshopFileDetails,
    dayz::Server,
    db::Singleton,
    download::{Download, DownloadEvent, DownloaderId as _},
    steam::Steam,
};
use anyhow::bail;
use derive_more::{Display, IsVariant};
use toasty::Db;
use tokio::sync::watch;
use tracing::instrument;

#[derive(Debug, Eq, PartialEq, PartialOrd, Ord, IsVariant, Copy, Clone, Default, Display)]
pub enum Lifecycle {
    #[default]
    Uninstalled,
    Installing,
    InstallFailed,
    Crashed,
    Stopped,
    Starting,
    Running,
}

#[derive(Debug, Clone)]
pub struct DayZRuntimeState {
    pub lifecycle: watch::Sender<Lifecycle>,
    pub install_events: watch::Sender<DownloadEvent>,
    pub kill_signal: watch::Sender<()>,
    /** Details, server_only */
    pub mods_pending: watch::Sender<Vec<(SteamWorkshopFileDetails, bool)>>,
}

impl DayZRuntimeState {
    #[instrument(level = "debug", skip_all, ret, err)]
    pub async fn new(db: &mut Db) -> anyhow::Result<Self> {
        let lifecycle = match Steam::get(db).await {
            Ok(steam) => {
                let server = Server::get(db).await?;
                let download_id =
                    steam.download_app(super::SERVER_APPID, &server.launch_params.data_path).id().to_pkey();
                Download::get_by_id(db, download_id)
                    .await
                    .map(|v| match v.is_downloaded {
                        true => Lifecycle::Stopped,
                        false => Lifecycle::Uninstalled,
                    })
                    .unwrap_or_default()
            }
            Err(err) if err.is_record_not_found() => Lifecycle::Uninstalled,
            Err(err) => bail!(err),
        };

        Ok(Self {
            lifecycle: watch::Sender::new(lifecycle),
            install_events: watch::Sender::default(),
            kill_signal: watch::Sender::default(),
            mods_pending: watch::Sender::default(),
        })
    }
}
