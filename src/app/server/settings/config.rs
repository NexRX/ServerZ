mod general;
mod security;

use crate::app::server;
use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, view},
};

pub const PAGE_DISPLAY_NAME: &str = "DayZ Config";

#[page]
pub async fn settings_config_page(cx: &Cx) -> Result<impl View> {
    server::server_guard(cx).await?;

    Ok(view! {
        general::general_form()
        security::security_form()
    })
}
