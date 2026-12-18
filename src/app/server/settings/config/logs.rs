use crate::{
    app::server::{self, settings::SUCCESS_CHECK_ELEMENT},
    components::prelude::*,
    dayz::{ConfigFlag, Server, ServerConfig, TimestampFormat},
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
struct LogsSettings {
    /// Format for timestamps in the `.rpt` file (value `Full`/`Short`).
    #[garde(custom(validate_timestamp_format))]
    #[fromsuper(into)]
    pub time_stamp_format: String,

    /// Logs the average server FPS (value in seconds); needs to have the `-doLogs` launch parameter active.
    #[garde(skip)]
    pub log_average_fps: u32,

    /// Logs the server memory usage (value in seconds); needs to have the `-doLogs` launch parameter active.
    #[garde(skip)]
    pub log_memory: u32,

    /// Logs the count of currently connected players (value in seconds); needs to have the `-doLogs` launch parameter active.
    #[garde(skip)]
    pub log_players: u32,

    /// Saves the server console log to a file in the folder with the other server logs.
    #[garde(ascii, length(min = 1, max = 255))]
    pub log_file: String,

    /// True for logs player hits only; false logs all hits (animals/infected).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub admin_log_player_hits_only: bool,

    /// True logs placement actions (traps, tents).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub admin_log_placement: bool,

    /// True logs basebuilding actions (build, dismantle, destroy).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub admin_log_build_actions: bool,

    /// True logs a periodic player list with position every 5 minutes.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub admin_log_player_list: bool,
}

fn validate_timestamp_format(value: &str, _: &&&()) -> garde::Result {
    match value {
        "Full" | "Short" => Ok(()),
        _ => Err(garde::Error::new("must be Full or Short")),
    }
}

impl From<TimestampFormat> for String {
    fn from(value: TimestampFormat) -> Self {
        match value {
            TimestampFormat::Full => "Full",
            TimestampFormat::Short => "Short",
        }
        .to_owned()
    }
}

impl TryFrom<String> for TimestampFormat {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        match value.as_str() {
            "Full" => Ok(Self::Full),
            "Short" => Ok(Self::Short),
            _ => Err(format!("invalid timestamp format: {value}")),
        }
    }
}

const LOGS_SUCCESS_ELEMENT_ID: &str = "logs-success-patch";

#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/config/logs")]
async fn patch_logs(cx: &Cx, Form(input): Form<LogsSettings>) -> Result<PatchElements> {
    server::server_guard(cx).await?;
    input.validate()?;

    let time_stamp_format = TimestampFormat::try_from(input.time_stamp_format)
        .map_err(|error| topcoat::Error::from_anyhow(anyhow::Error::msg(error)))?;

    toasty::update!(ServerConfig::filter_by_server_id(Server::SINGLETON_ID) {
        time_stamp_format,
        log_average_fps: input.log_average_fps,
        log_memory: input.log_memory,
        log_players: input.log_players,
        log_file: input.log_file,
        admin_log_player_hits_only: ConfigFlag::from(input.admin_log_player_hits_only),
        admin_log_placement: ConfigFlag::from(input.admin_log_placement),
        admin_log_build_actions: ConfigFlag::from(input.admin_log_build_actions),
        admin_log_player_list: ConfigFlag::from(input.admin_log_player_list),
    })
    .exec(&mut db(cx))
    .await?;

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", LOGS_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[component]
pub(super) async fn logs_form(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;

    Ok(view! {
        <form
            data-on:submit__prevent=((
                "@patch('",
                href!(patch_logs),
                "', {contentType: 'form'})",
            ))
        >
            fieldset(
                legend: "Logs",
                bordered: true,
                input(
                    legend: "Timestamp Format",
                    label: LogsSettingsValidation::TimeStampFormat.description(),
                    label_for: LogsSettingsValidation::TimeStampFormat.name(),
                    inner_attrs: LogsSettingsValidation::TimeStampFormat.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: String::from(server.config.time_stamp_format)
                )
                input(
                    legend: "Average FPS Log Interval",
                    label: LogsSettingsValidation::LogAverageFps.description(),
                    label_for: LogsSettingsValidation::LogAverageFps.name(),
                    inner_attrs: LogsSettingsValidation::LogAverageFps.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.log_average_fps.to_string()
                )
                input(
                    legend: "Memory Log Interval",
                    label: LogsSettingsValidation::LogMemory.description(),
                    label_for: LogsSettingsValidation::LogMemory.name(),
                    inner_attrs: LogsSettingsValidation::LogMemory.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.log_memory.to_string()
                )
                input(
                    legend: "Player Log Interval",
                    label: LogsSettingsValidation::LogPlayers.description(),
                    label_for: LogsSettingsValidation::LogPlayers.name(),
                    inner_attrs: LogsSettingsValidation::LogPlayers.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.log_players.to_string()
                )
                input(
                    legend: "Log File",
                    label: LogsSettingsValidation::LogFile.description(),
                    label_for: LogsSettingsValidation::LogFile.name(),
                    inner_attrs: LogsSettingsValidation::LogFile.attrs(cx),
                    control_width: InputControlWidth::Xl,
                    horizontal: true,
                    value: server.config.log_file.clone()
                )
                input(
                    legend: "Log Player Hits Only",
                    label: LogsSettingsValidation::AdminLogPlayerHitsOnly.description(),
                    label_for: LogsSettingsValidation::AdminLogPlayerHitsOnly.name(),
                    inner_attrs: LogsSettingsValidation::AdminLogPlayerHitsOnly.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.admin_log_player_hits_only.html_value()
                )
                input(
                    legend: "Log Placement Actions",
                    label: LogsSettingsValidation::AdminLogPlacement.description(),
                    label_for: LogsSettingsValidation::AdminLogPlacement.name(),
                    inner_attrs: LogsSettingsValidation::AdminLogPlacement.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.admin_log_placement.html_value()
                )
                input(
                    legend: "Log Basebuilding Actions",
                    label: LogsSettingsValidation::AdminLogBuildActions.description(),
                    label_for: LogsSettingsValidation::AdminLogBuildActions.name(),
                    inner_attrs: LogsSettingsValidation::AdminLogBuildActions.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.admin_log_build_actions.html_value()
                )
                input(
                    legend: "Log Player List",
                    label: LogsSettingsValidation::AdminLogPlayerList.description(),
                    label_for: LogsSettingsValidation::AdminLogPlayerList.name(),
                    inner_attrs: LogsSettingsValidation::AdminLogPlayerList.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.admin_log_player_list.html_value()
                )
                button(
                    ty: ButtonType::Submit,
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{LOGS_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(LOGS_SUCCESS_ELEMENT_ID)></div>
                )
            )
        </form>
    })
}
