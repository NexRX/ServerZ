mod depot_auth;

use std::env::consts::OS;

pub use depot_auth::*;
use server_z_macros::{arch_alt, github_release_asset_bytes};
use tracing::instrument;

use crate::download::{DepotAppDownload, HttpDownload};
use crate::{DATA_FOLDER, db::Singleton, guard::Guard};
use anyhow::Result;
use anyhow::ensure;
use constcat::concat;
use jiff::Timestamp;
use toasty::{Executor, Model};
use topcoat::context::Cx;

const STEAM_DATA_FOLDER: &str = concat!(DATA_FOLDER, "/steamdepot");

pub const DEPOT_BINARY_FILENAME: &str = "DepotDownloader";
pub const DEPOT_BINARY_FILEPATH: &str = concat!(DATA_FOLDER, "/bin/", DEPOT_BINARY_FILENAME);
const DEPOT_ZIP_FILENAME: &str = concat!("DepotDownloader-", OS, "-", arch_alt!(), ".zip");
const DEPOT_DOWNLOAD_ZIP_BYTES: u32 = github_release_asset_bytes!(
    "https://github.com/SteamRE/DepotDownloader/releases/tag/DepotDownloader_3.4.0",
    "DepotDownloader-{OS}-{ARCH_ALT}.zip"
);
const DEPOT_DOWNLOAD_BASE_URL: &str =
    "https://github.com/SteamRE/DepotDownloader/releases/download/DepotDownloader_3.4.0";
const DEPOT_DOWNLOAD_ZIP_URL: &str = concat!(DEPOT_DOWNLOAD_BASE_URL, "/", DEPOT_ZIP_FILENAME);

#[derive(Debug, Clone, Model)]
pub struct Steam {
    #[key]
    #[default(Steam::SINGLETON_ID)]
    pub id: u8,
    #[auto]
    pub created_at: Timestamp,
    #[auto]
    pub updated_at: Timestamp,

    pub steam_username: String,
    is_authenticated: bool,
}

// Methods
impl Steam {
    pub fn download_app(&self, app_id: u32, dir: impl ToString) -> DepotAppDownload {
        DepotAppDownload::builder().app_id(app_id).dir(dir.to_string()).steam_username(&self.steam_username).build()
    }

    pub fn download_mod(&self, app_id: u32, workshop_id: u64, dir: impl ToString) -> DepotAppDownload {
        DepotAppDownload::builder()
            .app_id(app_id)
            .workshop_id(workshop_id)
            .dir(dir.to_string())
            .steam_username(&self.steam_username)
            .build()
    }

    #[instrument(level = "trace", skip_all, ret, err)]
    pub async fn is_logged_in(&self) -> Result<bool> {
        Ok(self.is_authenticated && Self::login_challenge(&self.steam_username).await?)
    }
}

// Assoiated Depot Functions
impl Steam {
    pub fn new_login() -> DepotAuthenticator {
        DepotAuthenticator::new()
    }

    #[instrument(level = "trace", skip_all, ret, err)]
    pub async fn login_challenge(username: &str) -> Result<bool> {
        DepotAuthenticator::is_logged_in(username).await
    }

    pub async fn is_depot_downloaded() -> Result<bool> {
        std::fs::exists(DEPOT_BINARY_FILEPATH).map_err(Into::into)
    }

    pub fn depot_download() -> HttpDownload {
        HttpDownload::builder()
            .url(DEPOT_DOWNLOAD_ZIP_URL)
            .name(DEPOT_BINARY_FILENAME)
            .filename_in_archive(DEPOT_BINARY_FILENAME)
            .target(DEPOT_BINARY_FILEPATH)
            .total_download_bytes(DEPOT_DOWNLOAD_ZIP_BYTES as u64)
            .make_executable(true)
            .build()
    }
}

impl Singleton for Steam {
    async fn get(db: &mut dyn Executor) -> toasty::Result<Self> {
        Self::get_by_id(db, Self::SINGLETON_ID).await
    }
}

impl Guard for Steam {
    const REDIRECT_AVAILABLE: &str = "/setup/done";
    const REDIRECT_UNAVAILABLE: &str = "/setup/steam";

    async fn fetch_available(cx: &Cx) -> anyhow::Result<Self> {
        ensure!(Self::is_depot_downloaded().await?, "Depot is not downloaded");
        Self::fetch(cx).await.map_err(Into::into)
    }
}
