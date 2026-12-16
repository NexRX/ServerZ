#![allow(unused_attributes)]
#![recursion_limit = "256"]

mod app;
mod components;
mod crypto;
mod dayz;
mod db;
mod download;
mod error;
mod features;
mod guard;
mod steam;
mod user;
mod utils;

use constcat::concat;
pub(crate) use topcoat::view::emit as html;
use tracing::{info, instrument};

const STD_EVENT_BUFFER: usize = 64;

#[cfg(debug_assertions)]
pub const DATA_FOLDER: &str = "./data";
#[cfg(not(debug_assertions))]
pub const DATA_FOLDER: &str = "/var/lib/serverz";
pub const TMP_FOLDER: &str = concat!(DATA_FOLDER, "/tmp");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_logging();
    any_spawner::Executor::init_tokio()?;
    std::fs::create_dir_all(DATA_FOLDER)?;

    info!("Starting ServerZ");
    cleanup()?;

    let db = db::try_connect().await?;
    db::migrate(&db).await?;
    let router = app::router(db).await?;

    topcoat::start(router).await.map_err(Into::into)
}

fn init_logging() {
    #[cfg(debug_assertions)]
    const DEFAULT_LOGGING: &str = "serverz=debug";
    #[cfg(not(debug_assertions))]
    const DEFAULT_LOGGING: &str = "serverz=info";

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(DEFAULT_LOGGING)),
        )
        .with_target(false)
        .init();
}

#[instrument(level = "debug", ret, err)]
fn cleanup() -> anyhow::Result<()> {
    match std::fs::remove_dir_all(TMP_FOLDER) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    std::fs::create_dir_all(TMP_FOLDER)?;
    Ok(())
}
