pub mod dashboard;
pub mod settings;

pub use dashboard::*;
pub use settings::*;

use crate::{
    app::api::auth::me, dayz::Server, db::Singleton as _, ensure, guard::Guard as _, steam::Steam, user::Role,
};
use topcoat::context::{Cx, memoize};

#[memoize(as_ref)]
async fn server_guard(cx: &Cx) -> topcoat::Result<Server> {
    ensure!(me(cx).await?.role == Role::Owner, "Non-owner attempting to access server");
    Steam::require(cx).await?;
    Ok(Server::fetch(cx).await?)
}
