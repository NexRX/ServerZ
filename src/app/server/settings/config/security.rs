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
    router::{content::Form, href, route},
    view::{View, attributes, component, view},
};
use tracing::instrument;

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
pub(super) async fn security_form(cx: &Cx) -> Result<impl View> {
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
