use crate::{
    app::server::{self, settings::SUCCESS_CHECK_ELEMENT},
    components::prelude::*,
    dayz::{ConfigFlag, LightingConfig, Server, ServerConfig, ThirdPersonView},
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
struct GameplaySettings {
    /// Enable/disable voice over network (value 0-1).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub disable_von: bool,

    /// Toggles the 3rd person view for players (value 0-1).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub disable_3rd_person: bool,

    /// Toggles the cross-hair (value 0-1).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub disable_crosshair: bool,

    /// Initial in-game time of the server. `SystemTime` means the local time of the machine.
    /// Another possibility is to set the time to a value in `YYYY/MM/DD/HH/MM` format, e.g. `2015/4/8/17/23`.
    #[garde(ascii, length(min = 1, max = 20))]
    pub server_time: String,

    /// Accelerated time multiplier (0.1-64). At 24, time moves 24 times faster than normal and an entire day passes in one hour.
    #[garde(range(min = 0.1, max = 64.0))]
    pub server_time_acceleration: f32,

    /// Accelerated night time multiplier (0.1-64), also multiplied by `serverTimeAcceleration`.
    /// For example, if this is 4 and `serverTimeAcceleration` is 2, night time moves 8 times faster than normal and an entire night passes in 3 hours.
    #[garde(range(min = 0.1, max = 64.0))]
    pub server_night_time_acceleration: f32,

    /// Persistent time (value 0-1). The actual server time is saved to storage, so when active, the next server start will use the saved time value.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub server_time_persistent: bool,

    /// Respawn delay (in seconds) before the player is able to get a new character on the server when the previous one is dead.
    #[garde(skip)]
    pub respawn_time: u32,

    /// Highest terrain render distance on the server (if higher than `viewDistance` in the DayZ client profile, the client-side parameter applies).
    #[garde(skip)]
    pub default_visibility: u32,

    /// Highest object render distance on the server (if higher than `preferredObjectViewDistance` in the DayZ client profile, the client-side parameter applies).
    #[garde(skip)]
    pub default_object_view_distance: u32,

    /// `0` for brighter night, `1` for darker night, `2` for Sakhal-specific lighting; if `enableCfgGameplayFile` is enabled, this is overridden by the `WorldsData::lightingConfig` value.
    #[garde(range(min = 0, max = 2))]
    #[fromsuper(into)]
    pub lighting_config: u8,

    /// Disables personal light for all clients connected to the server.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub disable_personal_light: bool,

    /// Set to 1 to disable damage/destruction of fences and watchtowers.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub disable_base_damage: bool,

    /// Set to 1 to disable damage/destruction of tents, barrels, wooden crates, and sea chests.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub disable_container_damage: bool,

    /// Set to 1 to disable the respawn dialog (new characters will spawn randomly).
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub disable_respawn_dialog: bool,

    /// Alternative 3rd person toggle with the option of enabling it only while in a vehicle, added with 1.30 (`0` = disabled, `1` = enabled, `2` = enabled for vehicles only).
    #[garde(range(min = 0, max = 2))]
    #[fromsuper(into)]
    pub third_person_view: u8,

    /// Mission to load on server startup. <MissionName>.<TerrainName>
    #[garde(ascii, length(min = 1, max = 255))]
    pub mission: String,
}

const GAMEPLAY_SUCCESS_ELEMENT_ID: &str = "gameplay-success-patch";

#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/config/gameplay")]
async fn patch_gameplay(cx: &Cx, Form(input): Form<GameplaySettings>) -> Result<PatchElements> {
    server::server_guard(cx).await?;
    input.validate()?;

    let lighting_config = LightingConfig::try_from(input.lighting_config)
        .map_err(|error| topcoat::Error::from_anyhow(anyhow::Error::msg(error)))?;
    let third_person_view = ThirdPersonView::try_from(input.third_person_view)
        .map_err(|error| topcoat::Error::from_anyhow(anyhow::Error::msg(error)))?;

    toasty::update!(ServerConfig::filter_by_server_id(Server::SINGLETON_ID) {
        disable_von: ConfigFlag::from(input.disable_von),
        disable_3rd_person: ConfigFlag::from(input.disable_3rd_person),
        disable_crosshair: ConfigFlag::from(input.disable_crosshair),
        server_time: input.server_time,
        server_time_acceleration: input.server_time_acceleration,
        server_night_time_acceleration: input.server_night_time_acceleration,
        server_time_persistent: ConfigFlag::from(input.server_time_persistent),
        respawn_time: input.respawn_time,
        default_visibility: input.default_visibility,
        default_object_view_distance: input.default_object_view_distance,
        lighting_config,
        disable_personal_light: ConfigFlag::from(input.disable_personal_light),
        disable_base_damage: ConfigFlag::from(input.disable_base_damage),
        disable_container_damage: ConfigFlag::from(input.disable_container_damage),
        disable_respawn_dialog: ConfigFlag::from(input.disable_respawn_dialog),
        third_person_view,
        mission: input.mission,
    })
    .exec(&mut db(cx))
    .await?;

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", GAMEPLAY_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[component]
pub(super) async fn gameplay_form(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;
    let mut time_acceleration_attrs = GameplaySettingsValidation::ServerTimeAcceleration.attrs(cx);
    time_acceleration_attrs.insert(cx, "step", "any");
    let mut night_time_acceleration_attrs = GameplaySettingsValidation::ServerNightTimeAcceleration.attrs(cx);
    night_time_acceleration_attrs.insert(cx, "step", "any");

    Ok(view! {
        <form
            data-on:submit__prevent=((
                "@patch('",
                href!(patch_gameplay),
                "', {contentType: 'form'})",
            ))
        >
            fieldset(
                legend: "Gameplay",
                bordered: true,
                input(
                    legend: "Disable VoN",
                    label: GameplaySettingsValidation::DisableVon.description(),
                    label_for: GameplaySettingsValidation::DisableVon.name(),
                    inner_attrs: GameplaySettingsValidation::DisableVon.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_von.html_value()
                )
                input(
                    legend: "Disable 3rd Person",
                    label: GameplaySettingsValidation::Disable3rdPerson.description(),
                    label_for: GameplaySettingsValidation::Disable3rdPerson.name(),
                    inner_attrs: GameplaySettingsValidation::Disable3rdPerson.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_3rd_person.html_value()
                )
                input(
                    legend: "Disable Crosshair",
                    label: GameplaySettingsValidation::DisableCrosshair.description(),
                    label_for: GameplaySettingsValidation::DisableCrosshair.name(),
                    inner_attrs: GameplaySettingsValidation::DisableCrosshair.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_crosshair.html_value()
                )
                input(
                    legend: "Server Time",
                    label: GameplaySettingsValidation::ServerTime.description(),
                    label_for: GameplaySettingsValidation::ServerTime.name(),
                    inner_attrs: GameplaySettingsValidation::ServerTime.attrs(cx),
                    control_width: InputControlWidth::Xl,
                    horizontal: true,
                    value: server.config.server_time.clone()
                )
                input(
                    legend: "Time Acceleration",
                    label: GameplaySettingsValidation::ServerTimeAcceleration.description(

                    ),
                    label_for: GameplaySettingsValidation::ServerTimeAcceleration.name(),
                    inner_attrs: time_acceleration_attrs,
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.server_time_acceleration.to_string()
                )
                input(
                    legend: "Night Time Acceleration",
                    label: GameplaySettingsValidation::ServerNightTimeAcceleration.description(

                    ),
                    label_for: GameplaySettingsValidation::ServerNightTimeAcceleration.name(

                    ),
                    inner_attrs: night_time_acceleration_attrs,
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.server_night_time_acceleration.to_string()
                )
                input(
                    legend: "Persistent Time",
                    label: GameplaySettingsValidation::ServerTimePersistent.description(),
                    label_for: GameplaySettingsValidation::ServerTimePersistent.name(),
                    inner_attrs: GameplaySettingsValidation::ServerTimePersistent.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.server_time_persistent.html_value()
                )
                input(
                    legend: "Respawn Time",
                    label: GameplaySettingsValidation::RespawnTime.description(),
                    label_for: GameplaySettingsValidation::RespawnTime.name(),
                    inner_attrs: GameplaySettingsValidation::RespawnTime.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.respawn_time.to_string()
                )
                input(
                    legend: "Default Visibility",
                    label: GameplaySettingsValidation::DefaultVisibility.description(),
                    label_for: GameplaySettingsValidation::DefaultVisibility.name(),
                    inner_attrs: GameplaySettingsValidation::DefaultVisibility.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.default_visibility.to_string()
                )
                input(
                    legend: "Default Object View Distance",
                    label: GameplaySettingsValidation::DefaultObjectViewDistance.description(

                    ),
                    label_for: GameplaySettingsValidation::DefaultObjectViewDistance.name(

                    ),
                    inner_attrs: GameplaySettingsValidation::DefaultObjectViewDistance.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.default_object_view_distance.to_string()
                )
                input(
                    legend: "Lighting Config",
                    label: GameplaySettingsValidation::LightingConfig.description(),
                    label_for: GameplaySettingsValidation::LightingConfig.name(),
                    inner_attrs: GameplaySettingsValidation::LightingConfig.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: u8::from(server.config.lighting_config).to_string()
                )
                input(
                    legend: "Disable Personal Light",
                    label: GameplaySettingsValidation::DisablePersonalLight.description(),
                    label_for: GameplaySettingsValidation::DisablePersonalLight.name(),
                    inner_attrs: GameplaySettingsValidation::DisablePersonalLight.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_personal_light.html_value()
                )
                input(
                    legend: "Disable Base Damage",
                    label: GameplaySettingsValidation::DisableBaseDamage.description(),
                    label_for: GameplaySettingsValidation::DisableBaseDamage.name(),
                    inner_attrs: GameplaySettingsValidation::DisableBaseDamage.attrs(cx),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_base_damage.html_value()
                )
                input(
                    legend: "Disable Container Damage",
                    label: GameplaySettingsValidation::DisableContainerDamage.description(

                    ),
                    label_for: GameplaySettingsValidation::DisableContainerDamage.name(),
                    inner_attrs: GameplaySettingsValidation::DisableContainerDamage.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_container_damage.html_value()
                )
                input(
                    legend: "Disable Respawn Dialog",
                    label: GameplaySettingsValidation::DisableRespawnDialog.description(),
                    label_for: GameplaySettingsValidation::DisableRespawnDialog.name(),
                    inner_attrs: GameplaySettingsValidation::DisableRespawnDialog.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.disable_respawn_dialog.html_value()
                )
                input(
                    legend: "Third Person View",
                    label: GameplaySettingsValidation::ThirdPersonView.description(),
                    label_for: GameplaySettingsValidation::ThirdPersonView.name(),
                    inner_attrs: GameplaySettingsValidation::ThirdPersonView.attrs(cx),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: u8::from(server.config.third_person_view).to_string()
                )
                input(
                    legend: "Mission",
                    label: GameplaySettingsValidation::Mission.description(),
                    label_for: GameplaySettingsValidation::Mission.name(),
                    inner_attrs: GameplaySettingsValidation::Mission.attrs(cx),
                    control_width: InputControlWidth::Xl,
                    horizontal: true,
                    value: server.config.mission.clone()
                )
                button(
                    ty: ButtonType::Submit,
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{GAMEPLAY_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(GAMEPLAY_SUCCESS_ELEMENT_ID)></div>
                )
            )
        </form>
    })
}
