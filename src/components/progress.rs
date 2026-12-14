use crate::download::{AnyReceiver, DownloadEvent, DownloadEventSnapshot};
use server_z_macros::TailwindClass;
use tokio::sync::broadcast::Receiver;
use topcoat::{
    Result,
    context::Cx,
    runtime::connected,
    view::{Attributes, EmitToken, View, class, component, emit, live, view},
};

/// Progress colors matching daisyUI's color system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, TailwindClass)]
pub enum ProgressColor {
    #[class = "progress-neutral"]
    Neutral,
    #[default]
    #[class = "progress-primary"]
    Primary,
    #[class = "progress-secondary"]
    Secondary,
    #[class = "progress-accent"]
    Accent,
    #[class = "progress-info"]
    Info,
    #[class = "progress-success"]
    Success,
    #[class = "progress-warning"]
    Warning,
    #[class = "progress-error"]
    Error,
}

#[component]
pub async fn progress(
    cx: &Cx,
    #[default] value: f32,
    #[default(100f32)] max: f32,
    #[default] loading: bool,
    #[default] color: ProgressColor,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <progress
            value=((!loading).then_some(value))
            max=(max)
            class=(class!("progress", color.to_class(), attrs.remove("class")))
            (attrs)
        ></progress>
    })
}

#[component]
pub async fn download_progress(
    cx: &Cx,
    #[into] mut watch: AnyReceiver<DownloadEvent>,
    #[default] color: ProgressColor,
    #[default] attrs: Attributes,
) -> Result<impl View> {
    Ok(live! {
        if !connected(cx) {
            return emit! { progress(color: color, attrs: attrs) }
        }

        let mut has_extract_step = false;
        while let Some(event) = watch.recv_latest().await {
            let snapshot = DownloadEventSnapshot::from(event);
            if !has_extract_step && snapshot.has_extract_step {
                has_extract_step = true;
            }

            let percent = match (
                has_extract_step,
                snapshot.extracting || snapshot.completed,
            ) {
                (true, true) => 50f32 + (snapshot.percent.max(0.01f32) / 2f32),
                (true, false) => snapshot.percent.max(0.01f32) / 2f32,
                (false, _) => snapshot.percent,
            };

            emit! { progress(value: percent, color: color, attrs: attrs.clone()) }?;

            if snapshot.completed {
                break
            }
        }
        Ok(EmitToken)
    })
}
