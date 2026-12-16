use crate::app::api::auth::me;
use crate::components::prelude::*;
use crate::dayz::{self, DayZRuntimeState, Server, ServerLogs};
use crate::db::Singleton;
use crate::download::{AnyReceiver, Download, DownloadEvent};
use crate::guard::Guard as _;
use crate::steam::Steam;
use crate::user::Role;
use crate::wait_any;
use crate::{ensure, html};
use anyhow::bail;
use futures_util::{Stream, stream};
use tokio::sync::broadcast::error::RecvError;
use topcoat::Error;
use topcoat::router::content::sse::{self, KeepAlive, Sse};
use topcoat::router::route;
use topcoat::runtime::{Event, connected, procedure};
use topcoat::view::{attributes, live};
use topcoat::{
    Result,
    context::{Cx, context},
    router::page,
    view::{View, component, view},
};
use tracing::{debug, error, instrument, trace};

pub async fn dashboard_guard(cx: &Cx) -> Result<Server> {
    Steam::require(cx).await?;
    Ok(Server::fetch(cx).await?)
}

#[page]
pub async fn dashboard_page(cx: &Cx) -> Result<impl View> {
    dashboard_guard(cx).await?;

    Ok(view! {
        <main class="mx-auto px-4 py-4 flex flex-col gap-4">
            // Server Menubar
            <div class="flex flex-row bg-base-200 rounded-2xl w-full gap-4 p-2">
                server_name()
                divider(
                    direction: DividerDirection::Horizontal,
                    attrs: attributes! { class="ml-auto" }
                )
                start_btn()
                install_btn()
            </div>

            server_console()
        </main>
    })
}

#[component]
async fn server_name(cx: &Cx) -> Result<impl View> {
    let server = dashboard_guard(cx).await?;

    Ok(view! { <h1 class="text-center self-center font-bold">(&server.name)</h1> })
}

#[component]
async fn start_btn(cx: &Cx) -> Result<impl View> {
    let state = context::<DayZRuntimeState>(cx);
    let mut lifecycle = state.lifecycle.subscribe();
    Ok(live! {
        let is_connected = connected(cx);
        loop {
            let current = *lifecycle.borrow_and_update();
            let emitted = html! { button(disabled: !current.is_stopped(), "Start") }?;
            if !is_connected {
                return Ok(emitted);
            }
            lifecycle.changed().await?;
        }
    })
}

#[procedure]
async fn install_server(cx: &Cx) -> Result<()> {
    let server = dashboard_guard(cx).await?;
    let steam = Steam::require(cx).await?;
    let state = (*context::<DayZRuntimeState>(cx)).clone();
    let dl = steam.download_app(dayz::SERVER_APPID, server.launch_params.data_path);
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

            let emitted = html! {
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
            wait_any!(lifecycle, install_events);
        }
    })
}

#[instrument(level = "info", skip_all, err)]
#[route(GET "/api/sse/server-logs")]
async fn server_logs(cx: &Cx) -> Result<Sse<impl Stream<Item = Result<sse::Event>> + use<>>> {
    let me = me(cx).await?;
    ensure!(me.role == Role::Owner, "Non-owner attempting to access server logs");
    let logs = context::<ServerLogs>(cx).read().await.subscribe();

    debug!("Starting server log stream");
    let log_stream = stream::unfold(logs, |mut logs| async move {
        loop {
            match logs.recv().await {
                Ok(data) => {
                    trace!(?data, "Sending server log event");
                    return Some((sse::Event::new().id(format!("{}", data.seq_id)).json_data(&data), logs));
                }
                Err(RecvError::Lagged(skipped)) => {
                    tracing::warn!(skipped, "Log subscriber lagged");
                }
                Err(RecvError::Closed) => return None,
            };
        }
    });

    Ok(Sse::new(log_stream).keep_alive(KeepAlive::new()))
}

#[component]
async fn server_console(cx: &Cx) -> Result<impl View> {
    let logs = context::<ServerLogs>(cx);
    Ok(view! {
        <div class="w-full h-72 bg-base-200 rounded-2xl p-2">
            <div
                data-on:load="@get('/api/sse/server-logs')"
                class="w-full h-full bg-base-100 rounded-2xl"
            ></div>
        </div>
    })
}
