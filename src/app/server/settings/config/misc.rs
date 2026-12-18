use crate::{
    app::server::{self, settings::SUCCESS_CHECK_ELEMENT},
    components::prelude::*,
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

#[derive(Debug, JsonSchema, Validate, FormValidation, Serialize, Deserialize, FromSuper)]
#[fromsuper(from_type = "crate::dayz::ServerConfig")]
struct MiscSettings {
    /// DayZ server instance id, to identify the number of instances per box and their storage folders with persistence files.
    #[garde(range(min = 1))]
    pub instance_id: u32,

    /// Checks if the persistence files are corrupted and replaces corrupted ones with empty ones (value 0-1).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub storage_auto_fix: bool,

    /// Disables multi-account mitigation on consoles when true (default: false).
    #[serde(default)]
    #[garde(skip)]
    pub disable_multi_account_mitigation: bool,

    /// Shows info about the character using a debug window in a corner of the screen (value 0-1).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub enable_debug_monitor: bool,

    /// Sets the limit of how many players can be simulated per frame (for server performance gain).
    #[garde(range(min = 1))]
    pub simulated_players_batch: u32,

    /// Enables multi-threaded processing of the server's replication system. The number of worker threads is derived by settings of jobsystem in `dayzSettings.xml` through the `maxcores` and `reservedcores` parameters (value 0-1).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub multithreaded_replication: bool,

    /// Server FPS value under which the initial server FPS warning is triggered (minimum value is 11).
    #[garde(range(min = 11))]
    pub server_fps_warning: u32,

    /// True enables shot validation; false disables it.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub shot_validation: bool,
}

const MISC_SUCCESS_ELEMENT_ID: &str = "misc-success-patch";

#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/config/misc")]
async fn patch_misc(cx: &Cx, Form(input): Form<MiscSettings>) -> Result<PatchElements> {
    server::server_guard(cx).await?;
    input.validate()?;

    toasty::update!(ServerConfig::filter_by_server_id(Server::SINGLETON_ID) {
        instance_id: input.instance_id,
        storage_auto_fix: ConfigFlag::from(input.storage_auto_fix),
        disable_multi_account_mitigation: input.disable_multi_account_mitigation,
        enable_debug_monitor: ConfigFlag::from(input.enable_debug_monitor),
        simulated_players_batch: input.simulated_players_batch,
        multithreaded_replication: ConfigFlag::from(input.multithreaded_replication),
        server_fps_warning: input.server_fps_warning,
        shot_validation: ConfigFlag::from(input.shot_validation),
    })
    .exec(&mut db(cx))
    .await?;

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", MISC_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[component]
pub(super) async fn misc_form(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;

    Ok(view! {
        <form
            data-on:submit__prevent=((
                "@patch('",
                href!(patch_misc),
                "', {contentType: 'form'})",
            ))
        >
            fieldset(
                legend: "Misc",
                bordered: true,
                input(
                    legend: "Instance ID",
                    label: MiscSettingsValidation::InstanceId.description(),
                    label_for: MiscSettingsValidation::InstanceId.name(),
                    inner_attrs: MiscSettingsValidation::InstanceId.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.instance_id.to_string()
                )
                input(
                    legend: "Storage Auto Fix",
                    label: MiscSettingsValidation::StorageAutoFix.description(),
                    label_for: MiscSettingsValidation::StorageAutoFix.name(),
                    inner_attrs: MiscSettingsValidation::StorageAutoFix.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.storage_auto_fix.html_value()
                )
                input(
                    legend: "Disable Multi-Account Mitigation",
                    label: MiscSettingsValidation::DisableMultiAccountMitigation.description(

                    ),
                    label_for: MiscSettingsValidation::DisableMultiAccountMitigation.name(

                    ),
                    inner_attrs: MiscSettingsValidation::DisableMultiAccountMitigation.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_multi_account_mitigation.to_string()
                )
                input(
                    legend: "Enable Debug Monitor",
                    label: MiscSettingsValidation::EnableDebugMonitor.description(),
                    label_for: MiscSettingsValidation::EnableDebugMonitor.name(),
                    inner_attrs: MiscSettingsValidation::EnableDebugMonitor.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.enable_debug_monitor.html_value()
                )
                input(
                    legend: "Simulated Players Batch",
                    label: MiscSettingsValidation::SimulatedPlayersBatch.description(),
                    label_for: MiscSettingsValidation::SimulatedPlayersBatch.name(),
                    inner_attrs: MiscSettingsValidation::SimulatedPlayersBatch.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.simulated_players_batch.to_string()
                )
                input(
                    legend: "Multithreaded Replication",
                    label: MiscSettingsValidation::MultithreadedReplication.description(),
                    label_for: MiscSettingsValidation::MultithreadedReplication.name(),
                    inner_attrs: MiscSettingsValidation::MultithreadedReplication.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.multithreaded_replication.html_value()
                )
                input(
                    legend: "Server FPS Warning",
                    label: MiscSettingsValidation::ServerFpsWarning.description(),
                    label_for: MiscSettingsValidation::ServerFpsWarning.name(),
                    inner_attrs: MiscSettingsValidation::ServerFpsWarning.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.server_fps_warning.to_string()
                )
                input(
                    legend: "Shot Validation",
                    label: MiscSettingsValidation::ShotValidation.description(),
                    label_for: MiscSettingsValidation::ShotValidation.name(),
                    inner_attrs: MiscSettingsValidation::ShotValidation.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.shot_validation.html_value()
                )
                button(
                    ty: ButtonType::Submit,
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{MISC_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(MISC_SUCCESS_ELEMENT_ID)></div>
                )
            )
        </form>
    })
}
