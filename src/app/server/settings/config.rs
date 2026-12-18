use crate::{
    app::server::{self, settings::SUCCESS_CHECK_ELEMENT},
    components::prelude::*,
    crypto::Secret,
    dayz::{ConfigFlag, Server, ServerConfig},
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

pub const PAGE_DISPLAY_NAME: &str = "DayZ Config";

#[page]
pub async fn settings_config_page(cx: &Cx) -> Result<impl View> {
    server::server_guard(cx).await?;

    Ok(view! {
        general()
        security()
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

const GENERAL_SUCCESS_ELEMENT_ID: &str = "general-success-patch";
#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/config/general")]
async fn patch_general(cx: &Cx, Form(input): Form<GeneralSettings>) -> Result<PatchElements> {
    server::server_guard(cx).await?;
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
        .selector(concat!("#", GENERAL_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[component]
async fn general(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;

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
                    value: server.config.name.clone()
                )
                input(
                    legend: "Description",
                    label: GeneralSettingsValidation::Description.description(),
                    label_for: GeneralSettingsValidation::Description.name(),
                    inner_attrs: GeneralSettingsValidation::Description.attrs(cx),
                    ty: InputType::TextArea,
                    control_width: InputControlWidth::Xl,
                    horizontal: true,
                    value: server.config.description.clone()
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
                    value: server.config.motd.clone()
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
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{GENERAL_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(GENERAL_SUCCESS_ELEMENT_ID)></div>
                )
            )
        </form>
    })
}

#[derive(Debug, JsonSchema, Validate, FormValidation, Serialize, Deserialize, Hash, FromSuper)]
#[fromsuper(from_type = "crate::dayz::ServerConfig")]
struct SecuritySettings {
    /// Password to connect to the server.
    /// Save as empty for no password required
    #[garde(custom(Secret::allow_empty))]
    pub password: Secret,
    /// Password to become a server admin.
    /// Save as empty for no password required
    #[garde(custom(Secret::allow_empty))]
    pub password_admin: Secret,
    /// Enable/disable whitelist (value 0-1).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub enable_whitelist: bool,
    /// Disables the usage of `ban.txt` (default: false).
    #[serde(default)]
    #[garde(skip)]
    pub disable_banlist: bool,
    /// Disables usage of `priority.txt` (default: false).
    #[serde(default)]
    #[garde(skip)]
    pub disable_prioritylist: bool,

    /// Verifies `.pbos` against `.bisign` files (only 2 is supported).
    #[garde(range(min = 0, max = 2))]
    pub verify_signatures: u8,

    /// When enabled, the server will allow the connection only to clients with the same `.exe` revision as the server (value 0-1).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub force_same_build: bool,

    /// If set to 1, enables connection of clients with the `-filePatching` launch parameter enabled.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub allow_file_patching: bool,
}

const SECURITY_SUCCESS_ELEMENT_ID: &str = "security-success-patch";

#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/config/security")]
async fn patch_security(cx: &Cx, Form(input): Form<SecuritySettings>) -> Result<PatchElements> {
    server::server_guard(cx).await?;
    input.validate()?;

    toasty::update!(ServerConfig::filter_by_server_id(Server::SINGLETON_ID) {
        password: input.password,
        password_admin: input.password_admin,
        enable_whitelist: ConfigFlag::from(input.enable_whitelist),
        disable_banlist: input.disable_banlist,
        disable_prioritylist: input.disable_prioritylist,
        verify_signatures: input.verify_signatures,
        force_same_build: ConfigFlag::from(input.force_same_build),
        allow_file_patching: ConfigFlag::from(input.allow_file_patching),
    })
    .exec(&mut db(cx))
    .await?;

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", SECURITY_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[component]
async fn security(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;
    let mut password_attrs = SecuritySettingsValidation::Password.attrs(cx);
    password_attrs.remove("required");
    let mut password_admin_attrs = SecuritySettingsValidation::PasswordAdmin.attrs(cx);
    password_admin_attrs.remove("required");

    Ok(view! {
        <form
            data-on:submit__prevent=((
                "@patch('",
                href!(patch_security),
                "', {contentType: 'form'})",
            ))
        >
            fieldset(
                legend: "Security",
                bordered: true,
                input(
                    legend: "Password",
                    label: SecuritySettingsValidation::Password.description(),
                    label_for: SecuritySettingsValidation::Password.name(),
                    inner_attrs: password_attrs,
                    control_width: InputControlWidth::Md,
                    ty: InputType::Password,
                    horizontal: true,
                    value: server.config.password.to_string()
                )
                input(
                    legend: "Admin Password",
                    label: SecuritySettingsValidation::PasswordAdmin.description(),
                    label_for: SecuritySettingsValidation::PasswordAdmin.name(),
                    inner_attrs: password_admin_attrs,
                    control_width: InputControlWidth::Md,
                    ty: InputType::Password,
                    horizontal: true,
                    value: server.config.password_admin.to_string()
                )
                input(
                    legend: "Enable Whitelist",
                    label: SecuritySettingsValidation::EnableWhitelist.description(),
                    label_for: SecuritySettingsValidation::EnableWhitelist.name(),
                    inner_attrs: SecuritySettingsValidation::EnableWhitelist.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.enable_whitelist.html_value()
                )
                input(
                    legend: "Disable Banlist",
                    label: SecuritySettingsValidation::DisableBanlist.description(),
                    label_for: SecuritySettingsValidation::DisableBanlist.name(),
                    inner_attrs: SecuritySettingsValidation::DisableBanlist.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_banlist.to_string()
                )
                input(
                    legend: "Disable Prioritylist",
                    label: SecuritySettingsValidation::DisablePrioritylist.description(),
                    label_for: SecuritySettingsValidation::DisablePrioritylist.name(),
                    inner_attrs: SecuritySettingsValidation::DisablePrioritylist.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_prioritylist.to_string()
                )
                input(
                    legend: "Verify Signitures",
                    label: SecuritySettingsValidation::VerifySignatures.description(),
                    label_for: SecuritySettingsValidation::VerifySignatures.name(),
                    inner_attrs: SecuritySettingsValidation::VerifySignatures.attrs(cx),
                    control_width: InputControlWidth::Md,
                    horizontal: true,
                    value: server.config.verify_signatures.to_string()
                )
                input(
                    legend: "Force Same Build",
                    label: SecuritySettingsValidation::ForceSameBuild.description(),
                    label_for: SecuritySettingsValidation::ForceSameBuild.name(),
                    inner_attrs: SecuritySettingsValidation::ForceSameBuild.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.force_same_build.html_value()
                )
                input(
                    legend: "Allow File Patching",
                    label: SecuritySettingsValidation::AllowFilePatching.description(),
                    label_for: SecuritySettingsValidation::AllowFilePatching.name(),
                    inner_attrs: SecuritySettingsValidation::AllowFilePatching.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.allow_file_patching.html_value()
                )
                button(
                    ty: ButtonType::Submit,
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{SECURITY_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(SECURITY_SUCCESS_ELEMENT_ID)></div>
                )
            )
        </form>
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_form_allows_empty_passwords_and_omitted_toggles() {
        let Form(input) = Form::<SecuritySettings>::from_bytes(b"password=&password_admin=&verify_signatures=0")
            .expect("parse security form");

        assert!(input.validate().is_ok());
        assert!(!input.enable_whitelist);
        assert!(!input.disable_banlist);
        assert!(!input.disable_prioritylist);
        assert!(!input.force_same_build);
        assert!(!input.allow_file_patching);
    }
}
