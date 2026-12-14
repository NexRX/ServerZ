use crate::components::prelude::*;
use crate::dayz::{self, DayZRuntimeState};
use crate::download::{AnyReceiver, Download, DownloadEvent};
use crate::guard::Guard as _;
use crate::steam::Steam;
use anyhow::bail;
use topcoat::Error;
use topcoat::router::error::RedirectError;
use topcoat::runtime::{Event, connected, procedure};
use topcoat::view::{attributes, emit, live};
use topcoat::{
    Result,
    context::{Cx, context},
    router::page,
    view::{View, component, view},
};
use tracing::{error, trace};

pub async fn dashboard_guard(cx: &Cx) -> Result<Steam, RedirectError> {
    Steam::require(cx).await
}

#[page]
pub async fn dashboard_page(cx: &Cx) -> Result<impl View> {
    dashboard_guard(cx).await?;

    Ok(view! {
        <main class="mx-auto px-4 py-4">
            <div class="flex flex-row bg-base-200 rounded-2xl w-full gap-4 p-2">
                divider(
                    direction: DividerDirection::Horizontal,
                    attrs: attributes! { class="ml-auto" }
                )
                start_btn()
                install_btn()
            </div>
            "dashboard"
            <br />
            <br />
            <br />
            "bg dl"
            // backend_progress()
            <button>"Start"</button>
        </main>
    })
}

#[component]
async fn start_btn(cx: &Cx) -> Result<impl View> {
    let state = context::<DayZRuntimeState>(cx);
    let mut lifecycle = state.lifecycle.subscribe();
    Ok(live! {
        let is_connected = connected(cx);
        loop {
            let current = *lifecycle.borrow_and_update();
            let emitted = emit! { button(disabled: !current.is_stopped(), "Start") }?;
            if !is_connected {
                return Ok(emitted);
            }
            lifecycle.changed().await?;
        }
    })
}

#[procedure]
async fn install_server(cx: &Cx) -> Result<()> {
    let steam = dashboard_guard(cx).await?;
    let state = (*context::<DayZRuntimeState>(cx)).clone();
    let dl = steam.download_app(dayz::SERVER_APPID, dayz::SERVER_PATH);
    let sub = Download::subscribe(cx, &dl).await.map_err(Error::from_anyhow)?;
    state.install_events.send_replace(DownloadEvent::Uninitialized);
    state.lifecycle.send(dayz::Lifecycle::Installing)?;

    let mut sub = AnyReceiver::Watch(sub, false);
    tokio::spawn(async move {
        while let Some(event) = sub.recv_latest().await {
            match state.install_events.send(event) {
                Ok(_) => trace!("Sent event"),
                Err(err) => {
                    error!("Failed to send event: {err:?}");
                    bail!("Failed to send event: {err:?}");
                }
            };
        }
        Ok(())
    });

    match Download::start(cx, dl).await {
        Ok(_) => state.lifecycle.send(dayz::Lifecycle::Stopped)?,
        Err(_) => state.lifecycle.send(dayz::Lifecycle::InstallFailed)?,
    };

    Ok(())
}

#[component]
async fn install_btn(cx: &Cx) -> Result<impl View> {
    dashboard_guard(cx).await?;

    let state = context::<DayZRuntimeState>(cx);
    let mut lifecycle = state.lifecycle.subscribe();
    let mut install_events = state.install_events.subscribe();

    Ok(live! {
        let is_connected = connected(cx);
        loop {
            let current = *lifecycle.borrow_and_update();
            let percent = match &*install_events.borrow_and_update() {
                DownloadEvent::Downloading { percent, .. } | DownloadEvent::Extracting {
                    percent,
                    ..
                } => Some(*percent),
                DownloadEvent::Completed { .. } => Some(100.0),
                _ => None,
            };

            let emitted = emit! {
                button(
                    disabled: !current.is_uninstalled(),
                    attrs: attributes!(
                        @click=$(async |_e: Event| {
                            install_server().await;
                        })
                    ),
                    "Install"
                )

                if current.is_installing() {
                    <div class="toast">
                        <div class="alert alert-info">
                            <span>"Installing"</span>
                            progress(
                                value: percent.unwrap_or_default(),
                                loading: percent.is_none(),
                                attrs: attributes!(class="w-48")
                            )
                        </div>
                    </div>
                }
            }?;

            if !is_connected {
                return Ok(emitted);
            }
            tokio::select! {
                changed = lifecycle.changed() => changed?,
                changed = install_events.changed(), if current.is_installing() => changed?,
            }
        }
    })
}
