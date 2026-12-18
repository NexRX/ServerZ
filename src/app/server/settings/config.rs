mod gameplay;
mod general;
mod logs;
mod misc;
mod network;
mod network_bubble;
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
        network::network_form()
        gameplay::gameplay_form()
        security::security_form()
        logs::logs_form()
        network_bubble::network_bubble_form()
        misc::misc_form()
    })
}
