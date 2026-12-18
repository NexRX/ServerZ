use crate::{
    app::server::{self, settings::SUCCESS_CHECK_ELEMENT},
    components::prelude::*,
    dayz::{Server, ServerConfig},
    db::{Singleton, db},
};
use constcat::concat;
use fromsuper::FromSuper;
use garde::Validate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use server_z_macros::FormValidation;
use topcoat::{
    Result,
    context::Cx,
    datastar::{ElementPatchMode, PatchElements},
    router::{content::Form, href, page, route},
    view::{View, attributes, view},
};
use tracing::instrument;

pub const PAGE_DISPLAY_NAME: &str = "Mods";

#[page]
pub async fn settings_mods_page(cx: &Cx) -> Result<impl View> {
    // let server = server::server_guard(cx).await?;

    Ok(view! { "Unimplemented" })
}
