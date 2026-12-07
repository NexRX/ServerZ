use constcat::concat;
use toasty::Db;
use toasty::Executor;
use toasty::Result;
use toasty::migration::MigrationReport;
use topcoat::context::Cx;
use topcoat::context::context;
use tracing::instrument;

use crate::DATA_FOLDER;

const DATABASE_URL: &str = concat!("sqlite:", DATA_FOLDER, "/serverz.db");

#[instrument(level = "debug", err)]
pub async fn try_connect() -> Result<Db> {
    Db::builder().models(toasty::models!(crate::*)).connect(DATABASE_URL).await
}

/// Returns the application database handle.
pub fn db(cx: &Cx) -> Db {
    context::<Db>(cx).clone()
}

#[instrument(level = "info", skip_all, ret, err)]
pub async fn migrate(db: &Db) -> toasty::Result<MigrationReport> {
    static MIGRATIONS: toasty::migration::MigrationSet = toasty::embed_migrations!();
    MIGRATIONS.apply(db).await
}

pub trait Singleton: Sized {
    const SINGLETON_ID: u8 = 0;

    async fn get(db: &mut dyn Executor) -> Result<Self>;
    #[allow(dead_code)]
    async fn fetch(cx: &Cx) -> Result<Self> {
        Self::get(&mut db(cx)).await
    }
}
