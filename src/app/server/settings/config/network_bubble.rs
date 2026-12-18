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
struct NetworkBubbleSettings {
    /// Enables speedhack detection; values 1-10 (1 strict, 10 benevolent, can be float).
    #[garde(range(min = 1.0, max = 10.0))]
    pub speedhack_detection: f32,

    /// Network bubble distance for spawning close objects with items in them (e.g. backpacks), in meters; default value if not set is 20.
    #[garde(skip)]
    pub network_range_close: u32,

    /// Network bubble distance for spawning (despawn +10%) near inventory item objects, in meters; default value if not set is 150.
    #[garde(skip)]
    pub network_range_near: u32,

    /// Network bubble distance for spawning (despawn +10%) far objects (other than inventory items), in meters; default value if not set is 1000.
    #[garde(skip)]
    pub network_range_far: u32,

    /// Network bubble distance for spawning effects (currently only sound effects), in meters; default value if not set is 4000.
    #[garde(skip)]
    pub network_range_distant_effect: u32,

    /// Maximum time a bubble can take to iterate in seconds before it is logged to the console.
    #[garde(skip)]
    pub network_object_batch_log_slow: u32,

    /// Enables a limiter for object creation based on bandwidth statistics.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub network_object_batch_enforce_bandwidth_limits: bool,

    /// Switches the method used to find the bandwidth usage of a connection. If set to 0, it uses the total actual data sent since the last server frame; if set to 1, it uses a crude estimation.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub network_object_batch_use_estimated_bandwidth: bool,

    /// Determines if the bandwidth limit should be a factor of the maximum bandwidth that can be sent or a hard limit. The maximum bandwidth that can be sent fluctuates depending on demand in the system.
    #[serde(default)]
    #[garde(skip)]
    #[fromsuper(into)]
    pub network_object_batch_use_dynamic_maximum_bandwidth: bool,

    /// The actual bandwidth limit; could be a `[0,1]` value or a `[1,inf]` value depending on `networkObjectBatchUseDynamicMaximumBandwidth`.
    #[garde(range(min = 0.0))]
    pub network_object_batch_bandwidth_limit: f32,

    /// Number of objects in the create/destroy lists that are checked in a single server frame.
    #[garde(skip)]
    pub network_object_batch_compute: u32,

    /// Maximum number of objects that can be sent for creation.
    #[garde(skip)]
    pub network_object_batch_send_create: u32,

    /// Maximum number of objects that can be sent for deletion.
    #[garde(skip)]
    pub network_object_batch_send_delete: u32,
}

const NETWORK_BUBBLE_SUCCESS_ELEMENT_ID: &str = "network-bubble-success-patch";

#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/config/network-bubble")]
async fn patch_network_bubble(cx: &Cx, Form(input): Form<NetworkBubbleSettings>) -> Result<PatchElements> {
    server::server_guard(cx).await?;
    input.validate()?;

    toasty::update!(ServerConfig::filter_by_server_id(Server::SINGLETON_ID) {
        speedhack_detection: input.speedhack_detection,
        network_range_close: input.network_range_close,
        network_range_near: input.network_range_near,
        network_range_far: input.network_range_far,
        network_range_distant_effect: input.network_range_distant_effect,
        network_object_batch_log_slow: input.network_object_batch_log_slow,
        network_object_batch_enforce_bandwidth_limits: ConfigFlag::from(
            input.network_object_batch_enforce_bandwidth_limits,
        ),
        network_object_batch_use_estimated_bandwidth: ConfigFlag::from(
            input.network_object_batch_use_estimated_bandwidth,
        ),
        network_object_batch_use_dynamic_maximum_bandwidth: ConfigFlag::from(
            input.network_object_batch_use_dynamic_maximum_bandwidth,
        ),
        network_object_batch_bandwidth_limit: input.network_object_batch_bandwidth_limit,
        network_object_batch_compute: input.network_object_batch_compute,
        network_object_batch_send_create: input.network_object_batch_send_create,
        network_object_batch_send_delete: input.network_object_batch_send_delete,
    })
    .exec(&mut db(cx))
    .await?;

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", NETWORK_BUBBLE_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[component]
pub(super) async fn network_bubble_form(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;
    let mut speedhack_detection_attrs = NetworkBubbleSettingsValidation::SpeedhackDetection.attrs(cx);
    speedhack_detection_attrs.insert(cx, "step", "any");
    let mut bandwidth_limit_attrs = NetworkBubbleSettingsValidation::NetworkObjectBatchBandwidthLimit.attrs(cx);
    bandwidth_limit_attrs.insert(cx, "step", "any");

    Ok(view! {
        <form
            data-on:submit__prevent=((
                "@patch('",
                href!(patch_network_bubble),
                "', {contentType: 'form'})",
            ))
        >
            fieldset(
                legend: "Network Bubble",
                bordered: true,
                input(
                    legend: "Speedhack Detection",
                    label: NetworkBubbleSettingsValidation::SpeedhackDetection.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::SpeedhackDetection.name(),
                    inner_attrs: speedhack_detection_attrs,
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.speedhack_detection.to_string()
                )
                input(
                    legend: "Close Range",
                    label: NetworkBubbleSettingsValidation::NetworkRangeClose.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkRangeClose.name(),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkRangeClose.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_range_close.to_string()
                )
                input(
                    legend: "Near Range",
                    label: NetworkBubbleSettingsValidation::NetworkRangeNear.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkRangeNear.name(),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkRangeNear.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_range_near.to_string()
                )
                input(
                    legend: "Far Range",
                    label: NetworkBubbleSettingsValidation::NetworkRangeFar.description(),
                    label_for: NetworkBubbleSettingsValidation::NetworkRangeFar.name(),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkRangeFar.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_range_far.to_string()
                )
                input(
                    legend: "Distant Effect Range",
                    label: NetworkBubbleSettingsValidation::NetworkRangeDistantEffect.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkRangeDistantEffect.name(

                    ),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkRangeDistantEffect.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_range_distant_effect.to_string()
                )
                input(
                    legend: "Slow Iteration Log Threshold",
                    label: NetworkBubbleSettingsValidation::NetworkObjectBatchLogSlow.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkObjectBatchLogSlow.name(

                    ),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkObjectBatchLogSlow.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_object_batch_log_slow.to_string()
                )
                input(
                    legend: "Enforce Bandwidth Limits",
                    label: NetworkBubbleSettingsValidation::NetworkObjectBatchEnforceBandwidthLimits.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkObjectBatchEnforceBandwidthLimits.name(

                    ),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkObjectBatchEnforceBandwidthLimits.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.network_object_batch_enforce_bandwidth_limits.html_value(

                    )
                )
                input(
                    legend: "Use Estimated Bandwidth",
                    label: NetworkBubbleSettingsValidation::NetworkObjectBatchUseEstimatedBandwidth.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkObjectBatchUseEstimatedBandwidth.name(

                    ),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkObjectBatchUseEstimatedBandwidth.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.network_object_batch_use_estimated_bandwidth.html_value(

                    )
                )
                input(
                    legend: "Use Dynamic Maximum Bandwidth",
                    label: NetworkBubbleSettingsValidation::NetworkObjectBatchUseDynamicMaximumBandwidth.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkObjectBatchUseDynamicMaximumBandwidth.name(

                    ),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkObjectBatchUseDynamicMaximumBandwidth.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Md,
                    ty: InputType::Toggle,
                    horizontal: true,
                    value: server.config.network_object_batch_use_dynamic_maximum_bandwidth.html_value(

                    )
                )
                input(
                    legend: "Bandwidth Limit",
                    label: NetworkBubbleSettingsValidation::NetworkObjectBatchBandwidthLimit.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkObjectBatchBandwidthLimit.name(

                    ),
                    inner_attrs: bandwidth_limit_attrs,
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_object_batch_bandwidth_limit.to_string()
                )
                input(
                    legend: "Compute Batch",
                    label: NetworkBubbleSettingsValidation::NetworkObjectBatchCompute.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkObjectBatchCompute.name(

                    ),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkObjectBatchCompute.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_object_batch_compute.to_string()
                )
                input(
                    legend: "Send Create Batch",
                    label: NetworkBubbleSettingsValidation::NetworkObjectBatchSendCreate.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkObjectBatchSendCreate.name(

                    ),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkObjectBatchSendCreate.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_object_batch_send_create.to_string()
                )
                input(
                    legend: "Send Delete Batch",
                    label: NetworkBubbleSettingsValidation::NetworkObjectBatchSendDelete.description(

                    ),
                    label_for: NetworkBubbleSettingsValidation::NetworkObjectBatchSendDelete.name(

                    ),
                    inner_attrs: NetworkBubbleSettingsValidation::NetworkObjectBatchSendDelete.attrs(
                        cx,
                    ),
                    control_width: InputControlWidth::Xs,
                    horizontal: true,
                    value: server.config.network_object_batch_send_delete.to_string()
                )
                button(
                    ty: ButtonType::Submit,
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{NETWORK_BUBBLE_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "mx-auto w-72",
                    "Save"
                    <div class="iconify solar--diskette-bold-duotone"></div>
                    <div id=(NETWORK_BUBBLE_SUCCESS_ELEMENT_ID)></div>
                )
            )
        </form>
    })
}
