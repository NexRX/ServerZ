use crate::{
    dayz::{ServerLogs, launch_params::LaunchParams, mods::Mod},
    db::Singleton,
    guard::Guard,
};
use jiff::Timestamp;
use toasty::{Executor, Model};
use topcoat::context::{Cx, context};

#[derive(Debug, Model)]
pub struct Server {
    #[key]
    #[default(Server::SINGLETON_ID)]
    pub id: u8,
    #[auto]
    pub created_at: Timestamp,
    #[auto]
    pub updated_at: Timestamp,

    pub name: String,

    #[has_one]
    pub launch_params: LaunchParams,
    #[has_many]
    pub mods: Vec<Mod>,
}

impl Server {
    pub fn start(cx: &Cx) {
        todo!()
        // Update DayZRuntimeState & ServerLogs while the server is started in a background thread
    }

    pub fn logs<'a>(&self, cx: &'a Cx) -> &'a ServerLogs {
        context(cx)
    }
}

impl Singleton for Server {
    async fn get(db: &mut dyn Executor) -> toasty::Result<Self> {
        Server::get_by_id(db, Server::SINGLETON_ID).await
    }
}

impl Guard for Server {
    const REDIRECT_AVAILABLE: &str = "/setup/owner";
    const REDIRECT_UNAVAILABLE: &str = "/setup/server";

    async fn fetch_available(cx: &Cx) -> anyhow::Result<Self> {
        Server::fetch(cx).await.map_err(Into::into)
    }
}
