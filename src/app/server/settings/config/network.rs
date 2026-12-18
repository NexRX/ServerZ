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
    router::{content::Form, href, route},
    view::{View, attributes, component, view},
};
use tracing::instrument;

#[derive(Debug, JsonSchema, Validate, FormValidation, Serialize, Deserialize, Hash, FromSuper)]
#[fromsuper(from_type = "crate::dayz::ServerConfig")]
struct NetworkSettings {
    /// Voice over network codec quality, the higher the better (values 0-20).
    #[garde(range(min = 0, max = 20))]
    pub von_codec_quality: u8,

    /// Defines Steam query port; should fix the issue with the server not being visible in the client server browser.
    #[garde(range(min = 1, max = 65535))]
    pub steam_query_port: u16,

    /// Ping value in milliseconds from which the initial yellow ping warning is triggered.
    #[garde(range(max = 9999))]
    pub ping_warning: u32,

    /// Ping value in milliseconds from which the red ping warning is triggered.
    #[garde(range(max = 9999))]
    pub ping_critical: u32,

    /// Ping value in milliseconds from which a player is kicked from the server.
    #[garde(range(max = 9999))]
    pub max_ping: u32,

    /// Forces the port clients connect with.
    #[garde(range(min = 1, max = 65535))]
    pub client_port: u16,

    /// Communication protocol used with game server (use only number 1).
    #[garde(range(min = 1, max = 1))]
    pub guaranteed_updates: u8,
}

const NETWORK_SUCCESS_ELEMENT_ID: &str = "network-success-patch";

#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/config/network")]
async fn patch_network(cx: &Cx, Form(input): Form<NetworkSettings>) -> Result<PatchElements> {
    server::server_guard(cx).await?;
    input.validate()?;

    toasty::update!(ServerConfig::filter_by_server_id(Server::SINGLETON_ID) {
        von_codec_quality: input.von_codec_quality,
        steam_query_port: input.steam_query_port,
        ping_warning: input.ping_warning,
        ping_critical: input.ping_critical,
        max_ping: input.max_ping,
        client_port: input.client_port,
        guaranteed_updates: input.guaranteed_updates,
    })
    .exec(&mut db(cx))
    .await?;

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", NETWORK_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[component]
pub(super) async fn network_form(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;

    Ok(view! {
        <form
            data-on:submit__prevent=((
                "@patch('",
                href!(patch_network),
                "', {contentType: 'form'})",
            ))
        >
            fieldset(
                legend: "Network",
                bordered: true,
                input(
                    legend: "VoN Codec Quality",
                    label: NetworkSettingsValidation::VonCodecQuality.description(),
                    label_for: NetworkSettingsValidation::VonCodecQuality.name(),
                    inner_attrs: NetworkSettingsValidation::VonCodecQuality.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.von_codec_quality.to_string()
                )
                input(
                    legend: "Steam Query Port",
                    label: NetworkSettingsValidation::SteamQueryPort.description(),
                    label_for: NetworkSettingsValidation::SteamQueryPort.name(),
                    inner_attrs: NetworkSettingsValidation::SteamQueryPort.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.steam_query_port.to_string()
                )
                input(
                    legend: "Ping Warning",
                    label: NetworkSettingsValidation::PingWarning.description(),
                    label_for: NetworkSettingsValidation::PingWarning.name(),
                    inner_attrs: NetworkSettingsValidation::PingWarning.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.ping_warning.to_string()
                )
                input(
                    legend: "Ping Critical",
                    label: NetworkSettingsValidation::PingCritical.description(),
                    label_for: NetworkSettingsValidation::PingCritical.name(),
                    inner_attrs: NetworkSettingsValidation::PingCritical.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.ping_critical.to_string()
                )
                input(
                    legend: "Max Ping",
                    label: NetworkSettingsValidation::MaxPing.description(),
                    label_for: NetworkSettingsValidation::MaxPing.name(),
                    inner_attrs: NetworkSettingsValidation::MaxPing.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.max_ping.to_string()
                )
                input(
                    legend: "Client Port",
                    label: NetworkSettingsValidation::ClientPort.description(),
                    label_for: NetworkSettingsValidation::ClientPort.name(),
                    inner_attrs: NetworkSettingsValidation::ClientPort.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.client_port.to_string()
                )
                input(
                    legend: "Guaranteed Updates",
                    label: NetworkSettingsValidation::GuaranteedUpdates.description(),
                    label_for: NetworkSettingsValidation::GuaranteedUpdates.name(),
                    inner_attrs: NetworkSettingsValidation::GuaranteedUpdates.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.guaranteed_updates.to_string()
                )
                button(
                    ty: ButtonType::Submit,
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{NETWORK_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(NETWORK_SUCCESS_ELEMENT_ID)></div>
                )
            )
        </form>
    })
}
