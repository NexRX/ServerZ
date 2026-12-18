use crate::{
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
    view::{View, attributes, component, view},
};
use tracing::instrument;

#[page]
pub async fn settings_page(cx: &Cx) -> Result<impl View> {
    super::server_guard(cx).await?;

    Ok(view! {
        <main class="mx-auto px-4 py-4 flex flex-col gap-4 max-w-7xl">
            breadcrumbs(
                breadcrumb(href: href!(super::dashboard_page), "Dashboard")
                breadcrumb(href: href!(settings_page), "Settings")
            )
            general()
        </main>
    })
}

#[derive(Debug, JsonSchema, Validate, FormValidation, Serialize, Deserialize, Hash, FromSuper)]
#[fromsuper(from_type = "crate::dayz::ServerConfig")]
struct GeneralSettings {
    /// Server name. (Serialized as hostname)
    #[garde(ascii, length(min = 3, max = 255))]
    pub name: String,

    /// Description of the server. Gets displayed to users in the client server browser, max length 255 characters.
    /// Use `\\n` to insert a line break, e.g. `Line 1\\nLine 2` will be displayed on two lines.
    /// Example: `Vanilla, no mods needed\\n3rd person: OFF\\nDay 3h / night 1h (real time)\\nRestart every 8h\\n\\nDiscord: example.gg/abc`.
    #[garde(ascii, length(min = 0, max = 255))]
    pub description: String,

    /// Maximum amount of players.
    #[garde(range(min = 1, max = 255))]
    pub max_players: u16,

    /// Number of players concurrently processed during the login process.
    /// Should prevent massive performance drop during connection when a lot of people are connecting at the same time.
    #[garde(range(min = 1, max = 255))]
    pub login_queue_concurrent_players: u32,

    /// Maximum number of players that can wait in the login queue.
    #[garde(range(min = 1, max = 255))]
    pub login_queue_max_players: u32,

    /// Message of the day displayed in the in-game chat.
    #[garde(length(max = 7), inner(ascii, length(min = 0, max = 1000)))]
    #[serde(deserialize_with = "deserialize_input_list")]
    pub motd: Vec<String>,

    /// Time interval (in seconds) between each message of the day.
    #[garde(skip)]
    pub motd_interval: u32,
}
const SUCCESS_CHECK_ELEMENT: &str =
    r#"<div class="iconify solar--check-circle-bold-duotone text-success text-2xl anim-success-circle"></div>"#;

const GENERAL_SETTINGS_PATCH: &str = "general-settings-patch";

#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/general")]
async fn patch_general(cx: &Cx, Form(input): Form<GeneralSettings>) -> Result<PatchElements> {
    super::server_guard(cx).await?;
    input.validate()?;

    toasty::update!(ServerConfig::filter_by_server_id(Server::SINGLETON_ID) {
        name: input.name,
        description: input.description,
        max_players: input.max_players,
        login_queue_concurrent_players: input.login_queue_concurrent_players,
        login_queue_max_players: input.login_queue_max_players,
        motd: input.motd,
        motd_interval: input.motd_interval,
    })
    .exec(&mut db(cx))
    .await?;

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", GENERAL_SETTINGS_PATCH))
        .mode(ElementPatchMode::Replace))
}

#[component]
pub async fn general(cx: &Cx) -> Result<impl View> {
    let server = super::server_guard(cx).await?;

    Ok(view! {
        <form
            data-on:submit__prevent=((
                "@patch('",
                href!(patch_general),
                "', {contentType: 'form'})",
            ))
        >
            fieldset(
                legend: "General",
                bordered: true,
                input(
                    legend: "Server Name",
                    label: GeneralSettingsValidation::Name.description(),
                    label_for: GeneralSettingsValidation::Name.name(),
                    inner_attrs: GeneralSettingsValidation::Name.attrs(cx),
                    control_width: InputControlWidth::Xl,
                    horizontal: true,
                    value: server.config.name
                )
                input(
                    legend: "Description",
                    label: GeneralSettingsValidation::Description.description(),
                    label_for: GeneralSettingsValidation::Description.name(),
                    inner_attrs: GeneralSettingsValidation::Description.attrs(cx),
                    ty: InputType::TextArea,
                    control_width: InputControlWidth::Xl,
                    horizontal: true,
                    value: server.config.description
                )
                input(
                    legend: "Max Players",
                    label: GeneralSettingsValidation::MaxPlayers.description(),
                    label_for: GeneralSettingsValidation::MaxPlayers.name(),
                    inner_attrs: GeneralSettingsValidation::MaxPlayers.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.max_players.to_string()
                )
                input(
                    legend: "Login Queue",
                    label: GeneralSettingsValidation::LoginQueueMaxPlayers.description(),
                    label_for: GeneralSettingsValidation::LoginQueueMaxPlayers.name(),
                    inner_attrs: GeneralSettingsValidation::LoginQueueMaxPlayers.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.login_queue_max_players.to_string()
                )
                input(
                    legend: "Login Queue (Concurrent Players)",
                    label: GeneralSettingsValidation::LoginQueueConcurrentPlayers.description(

                    ),
                    label_for: GeneralSettingsValidation::LoginQueueConcurrentPlayers.name(

                    ),
                    inner_attrs: GeneralSettingsValidation::LoginQueueConcurrentPlayers.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.login_queue_concurrent_players.to_string()
                )
                input_list(
                    legend: "MOTD (Message of the Day)",
                    hint: GeneralSettingsValidation::Motd.description(),
                    name: GeneralSettingsValidation::Motd.name(),
                    ty: InputType::TextArea,
                    max_items: 7usize,
                    inner_attrs: attributes! { maxlength="1000" rows="2" },
                    value: server.config.motd
                )
                input(
                    legend: "MOTD Interval",
                    label: GeneralSettingsValidation::MotdInterval.description(),
                    label_for: GeneralSettingsValidation::MotdInterval.name(),
                    inner_attrs: GeneralSettingsValidation::MotdInterval.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.motd_interval.to_string()
                )

                button(
                    ty: ButtonType::Submit,
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(GENERAL_SETTINGS_PATCH)></div>
                )
            )
        </form>
    })
}
