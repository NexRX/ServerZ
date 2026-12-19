use crate::{
    app::server::{self, settings::SUCCESS_CHECK_ELEMENT},
    components::prelude::*,
    dayz::{LaunchParams, Server},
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

pub const PAGE_DISPLAY_NAME: &str = "Launcher";

#[derive(Debug, JsonSchema, Validate, FormValidation, Serialize, Deserialize, Hash, FromSuper)]
#[fromsuper(from_type = "crate::dayz::LaunchParams")]
struct LaunchOptions {
    /// Path containing all data specific to the server (e.g. profiles, configs, missions, battleye, etc)
    #[garde(ascii, length(min = 1, max = 32767))]
    pub data_path: String,
    /// Port to have dedicated server listen on
    #[garde(range(min = 0, max = 65535))]
    pub port: u16,
    /// Sets the number of logical CPU cores to use for parallel tasks processing. It should be less or equal than the numbers of available cores.
    #[garde(range(min = 3, max = 256))]
    pub cpu_count: u16,
    /// Enables all log messages in the server RPT file
    #[garde(skip)]
    #[serde(default)]
    pub do_logs: bool,
    /// Enables the admin log
    #[garde(skip)]
    #[serde(default)]
    pub admin_logs: bool,
    /// Enables the network traffic logging
    #[garde(skip)]
    #[serde(default)]
    pub net_logs: bool,
    /// Stops the server when frozen for more than 5 min and create a dump file
    #[garde(skip)]
    #[serde(default)]
    pub freeze_check: bool,
    /// Ensures that only PBOs are loaded and NO unpacked data.
    #[garde(skip)]
    #[serde(default)]
    pub file_patching: bool,
    /// Limits server FPS to specified value (current max is 200) to lower CPU usage of low population servers.
    #[garde(range(min = 1, max = 9999))]
    pub limit_fps: u16,
    /// Defines custom root folder for storage location.
    #[garde(ascii, length(min = 1, max = 32767))]
    pub storage_path: Option<String>,
}

const LAUNCHER_PARAMS_SUCCESS_ELEMENT_ID: &str = "launcher-parameters-success-patch";
#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/launcher/parameters")]
async fn patch_launcher_parameters(cx: &Cx, Form(input): Form<LaunchOptions>) -> Result<PatchElements> {
    server::server_guard(cx).await?;
    input.validate()?;

    toasty::update!(LaunchParams::filter_by_server_id(Server::SINGLETON_ID) {
        data_path: input.data_path,
        port: input.port,
        cpu_count: input.cpu_count,
        do_logs: input.do_logs,
        admin_logs: input.admin_logs,
        net_logs: input.net_logs,
        freeze_check: input.freeze_check,
        file_patching: input.file_patching,
        limit_fps: input.limit_fps,
        storage_path: input.storage_path,
    })
    .exec(&mut db(cx))
    .await?;

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", LAUNCHER_PARAMS_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[page]
pub async fn launcher_page(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;

    Ok(view! {
        <form
            data-on:submit__prevent=((
                "@patch('",
                href!(patch_launcher_parameters),
                "', {contentType: 'form'})",
            ))
        >
            fieldset(
                legend: "Launcher Options",
                bordered: true,
                input(
                    legend: "Data Path",
                    label: LaunchOptionsValidation::DataPath.description(),
                    label_for: LaunchOptionsValidation::DataPath.name(),
                    inner_attrs: LaunchOptionsValidation::DataPath.attrs(cx),
                    control_width: InputControlWidth::Xl,
                    horizontal: true,
                    value: server.launch_params.data_path.clone()
                )
                input(
                    legend: "Port",
                    label: LaunchOptionsValidation::Port.description(),
                    label_for: LaunchOptionsValidation::Port.name(),
                    inner_attrs: LaunchOptionsValidation::Port.attrs(cx),
                    control_width: InputControlWidth::Sm,
                    horizontal: true,
                    value: server.launch_params.port.to_string()
                )
                input(
                    legend: "CPU Count",
                    label: LaunchOptionsValidation::CpuCount.description(),
                    label_for: LaunchOptionsValidation::CpuCount.name(),
                    inner_attrs: LaunchOptionsValidation::CpuCount.attrs(cx),
                    control_width: InputControlWidth::Sm,
                    horizontal: true,
                    value: server.launch_params.cpu_count.to_string()
                )
                fieldset(
                    legend: Some("Enabled Logging"),
                    class: "border border-base-300 rounded-box p-4",
                    checkbox(
                        label: "General (Do)",
                        attrs: LaunchOptionsValidation::DoLogs.attrs(cx),
                        value: server.launch_params.do_logs
                    )
                    checkbox(
                        label: "Admin",
                        attrs: LaunchOptionsValidation::AdminLogs.attrs(cx),
                        value: server.launch_params.admin_logs
                    )
                    checkbox(
                        label: "Network",
                        attrs: LaunchOptionsValidation::NetLogs.attrs(cx),
                        value: server.launch_params.net_logs
                    )
                )
                input(
                    legend: "Freeze Check",
                    label: LaunchOptionsValidation::FreezeCheck.description(),
                    label_for: LaunchOptionsValidation::FreezeCheck.name(),
                    inner_attrs: LaunchOptionsValidation::FreezeCheck.attrs(cx),
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.launch_params.freeze_check.to_string()
                )
                input(
                    legend: "File Patching",
                    label: LaunchOptionsValidation::FilePatching.description(),
                    label_for: LaunchOptionsValidation::FilePatching.name(),
                    inner_attrs: LaunchOptionsValidation::FilePatching.attrs(cx),
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.launch_params.file_patching.to_string()
                )
                input(
                    legend: "Limit FPS",
                    label: LaunchOptionsValidation::LimitFps.description(),
                    label_for: LaunchOptionsValidation::LimitFps.name(),
                    inner_attrs: LaunchOptionsValidation::LimitFps.attrs(cx),
                    control_width: InputControlWidth::Sm,
                    horizontal: true,
                    value: server.launch_params.limit_fps.to_string()
                )
                input(
                    legend: "Storage Path",
                    label: LaunchOptionsValidation::StoragePath.description(),
                    label_for: LaunchOptionsValidation::StoragePath.name(),
                    inner_attrs: LaunchOptionsValidation::StoragePath.attrs(cx),
                    control_width: InputControlWidth::Xl,
                    horizontal: true,
                    value: server.launch_params.storage_path.clone().unwrap_or_default()
                )
                button(
                    ty: ButtonType::Submit,
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{LAUNCHER_PARAMS_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(LAUNCHER_PARAMS_SUCCESS_ELEMENT_ID)></div>
                )
            )
        </form>
    })
}
