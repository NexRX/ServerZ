use futures_util::{FutureExt, stream};
use serde::Serialize;
use server_z_macros::TailwindClass;
use tokio_stream::Stream;
use topcoat::{
    Result,
    context::Cx,
    datastar::PatchSignals,
    router::{
        content::sse::{Event, KeepAlive, Sse},
        route,
    },
    view::{Attributes, Child, View, class, component, view},
};

use crate::{
    dayz,
    download::{DownloadEvent, Downloader, ReceiveLatest},
    guard::Guard,
    steam::Steam,
};

#[derive(Serialize, Default)]
struct Progress {
    starting: bool,
    download: f32,
    download_bytes: Option<f32>,
    download_file: Option<String>,
    extract: f32,
}

#[route(GET "/api/progress")]
async fn progress(cx: &Cx) -> Result<Sse<impl Stream<Item = Result<Event>> + use<>>> {
    let steam = Steam::require(cx).await?;
    let downloader = steam.download_app(dayz::SERVER_APPID, dayz::SERVER_PATH);
    let sub = downloader.subscribe();
    downloader.start_bg(cx);

    let has_extract_step = downloader.has_extract_step();

    let events = stream::unfold(
        (sub, Progress { starting: true, ..Default::default() }, has_extract_step),
        |(mut sub, mut progress, mut has_extract_step)| async move {
            if progress.starting {
                let event = PatchSignals::json(&progress).map(Into::into);
                progress.starting = false;
                return Some((event, (sub, progress, has_extract_step)));
            }
            let event = sub.recv_latest().await?;

            match event {
                DownloadEvent::Downloading { current, current_file, total, has_extract_step: has_extract, .. } => {
                    has_extract_step = has_extract;
                    progress.download = percentage(current, total);
                    progress.download_file = Some(current_file.to_string());

                    // DepotDownloader reports a percentage here, not bytes.
                    progress.download_bytes = None;
                }
                DownloadEvent::Extracting { current, total, .. } => {
                    progress.download = 100.0;
                    progress.extract = percentage(current, total);
                }
                DownloadEvent::Completed { .. } => {
                    progress.download = 100.0;
                    if has_extract_step {
                        progress.extract = 100.0;
                    }
                }
                DownloadEvent::Failed { .. } => {
                    // Keep the last progress values.
                }
            }

            let event = PatchSignals::json(&progress).map(Into::into);
            Some((event, (sub, progress, has_extract_step)))
        },
    );

    Ok(Sse::new(events).keep_alive(KeepAlive::new()))
}

fn percentage(current: f32, total: f32) -> f32 {
    if total > 0.0 { (current / total * 100.0).clamp(0.0, 100.0) } else { 0.0 }
}

#[component]
pub async fn backend_progress(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <progress
            data-init="@get('/api/progress')"
            data-attr:value="$starting ? null : $download"
            class="progress w-56"
            value="0"
            max="100"
        ></progress>
        <output data-text="$download">"0"</output>
    })
}
