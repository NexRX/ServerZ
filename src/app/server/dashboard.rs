use crate::components::prelude::*;
use crate::dayz::{self, DayZRuntimeState, Lifecycle, LogBuffer, ServerLogs};
use crate::download::{AnyReceiver, Download, DownloadEvent};
use crate::guard::Guard as _;
use crate::steam::Steam;
use crate::utils::ansi::ansi_to_html;
use crate::wait_any;
use crate::{ensure, html};
use anyhow::bail;
use futures_util::{Stream, stream};
use std::time::Duration;
use topcoat::Error;
use topcoat::router::content::sse::{self, KeepAlive, Sse};
use topcoat::router::{query_params, route};
use topcoat::runtime::{Event, connected, procedure};
use topcoat::view::{attributes, live};
use topcoat::{
    Result,
    context::{Cx, context},
    router::page,
    view::{View, component, view},
};
use tracing::{debug, error, instrument, trace};

pub const PAGE_DISPLAY_NAME: &str = "Dashboard";

#[page]
pub async fn dashboard_page(cx: &Cx) -> Result<impl View> {
    super::server_guard(cx).await?;

    Ok(view! {
        <main class="mx-auto px-4 py-4 flex flex-col gap-4 w-full">
            // Server Menubar
            <div
                class="flex flex-row bg-base-200 rounded-2xl w-full gap-4 p-2 items-center"
            >
                server_name()
                server_status()
                divider(
                    direction: DividerDirection::Horizontal,
                    attrs: attributes! { class="ml-auto mr-0" }
                )
                settings_btn()
                start_btn()
                install_btn()
            </div>

            server_console()
        </main>
    })
}

#[component]
async fn server_name(cx: &Cx) -> Result<impl View> {
    let server = super::server_guard(cx).await?;

    Ok(view! { <h1 class="text-center font-bold">(&server.config.name)</h1> })
}

#[component]
async fn server_status(cx: &Cx) -> Result<impl View> {
    let state = context::<DayZRuntimeState>(cx);
    let mut lifecycle = state.lifecycle.subscribe();
    Ok(live! {
        let is_connected = connected(cx);
        loop {
            let current = *lifecycle.borrow_and_update();

            let (color, ping) = match current {
                dayz::Lifecycle::Uninstalled => (StatusColor::Neutral, false),
                dayz::Lifecycle::Installing => (StatusColor::Accent, true),
                dayz::Lifecycle::InstallFailed => (StatusColor::Error, false),
                dayz::Lifecycle::Crashed => (StatusColor::Error, false),
                dayz::Lifecycle::Stopped => (StatusColor::Neutral, false),
                dayz::Lifecycle::Starting => (StatusColor::Success, true),
                dayz::Lifecycle::Running => (StatusColor::Success, false),
            };

            let emitted = html! { tooltip(text: current.to_string(), placement: TooltipPlacement::Right, status(color: color, ping: ping, size: StatusSize::Lg)) }?;
            if !is_connected {
                return Ok(emitted);
            }
            lifecycle.changed().await?;
        }
    })
}

#[instrument(level = "info", skip(cx), err)]
#[procedure]
async fn toggle_server(cx: &Cx, start: bool) -> Result<()> {
    let server = super::server_guard(cx).await?;

    let lifecycle = *server.state(cx).lifecycle.borrow();

    match start {
        true => {
            ensure!(
                matches!(lifecycle, Lifecycle::Stopped | Lifecycle::Crashed),
                "Trying to start server when its not stopped/crashed"
            );
            server.clone().start(cx);
        }
        false => {
            ensure!(
                !matches!(lifecycle, Lifecycle::Stopped | Lifecycle::Crashed),
                "Trying to stop server when its not stopped/crashed"
            );
            let state = server.state(cx);
            state.kill_signal.send(())?;
        }
    }

    Ok(())
}

#[instrument(level = "info", skip_all, err)]
#[component]
async fn start_btn(cx: &Cx) -> Result<impl View> {
    let state = context::<DayZRuntimeState>(cx);
    let mut lifecycle = state.lifecycle.subscribe();
    Ok(live! {
        let is_connected = connected(cx);
        loop {
            let current = *lifecycle.borrow_and_update();
            let toggle_stop = current.is_starting() || current.is_running();

            let btn_txt = if toggle_stop { "Kill" } else { "Start" };

            let emitted = html! { button(disabled: !(current.is_stopped() || current.is_crashed()) && !toggle_stop, attrs: attributes! { @click=$(async |_e: Event| {toggle_server(!toggle_stop).await;})}, (btn_txt)) }?;
            if !is_connected {
                return Ok(emitted);
            }
            lifecycle.changed().await?;
        }
    })
}

#[procedure]
async fn install_server(cx: &Cx) -> Result<()> {
    let server = super::server_guard(cx).await?;
    let steam = Steam::require(cx).await?;
    let state = server.state(cx).clone();
    let dl = steam.download_app(dayz::SERVER_APPID, &server.launch_params.data_path);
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
    super::server_guard(cx).await?;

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

            let install_mode = matches!(
                current,
                Lifecycle::Uninstalled
                    | Lifecycle::Installing
                    | Lifecycle::InstallFailed,
            );

            let emitted = html! {
                button(
                    disabled: !current.is_uninstalled(),
                    attrs: attributes!(
                        @click=$(async |_e: Event| {
                            install_server().await;
                        })
                    ),
                    (if install_mode { "Install" } else { "Update" })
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

#[component]
async fn settings_btn(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        tooltip(
            text: "Settings",
            placement: TooltipPlacement::Left,
            <a
                class="iconify text-2xl align-text-bottom solar--settings-bold-duotone hover:text-primary hover:cursor-pointer"
                href=(super::default_ref())
            ></a>
        )
    })
}

#[instrument(level = "debug", skip_all, err)]
#[route(GET "/api/sse/server-logs")]
async fn server_logs(cx: &Cx) -> Result<Sse<impl Stream<Item = Result<sse::Event>> + use<>>> {
    super::server_guard(cx).await?;

    #[topcoat::router::query_params]
    struct QueryParams {
        after: Option<usize>,
    }

    let after_seq_id = query_params::<QueryParams>(cx)
        .map(|v| v.after)
        .unwrap_or_default()
        .or_else(|| sse::last_event_id(cx).and_then(|id| id.parse::<usize>().ok()))
        .unwrap_or_default();

    debug!(after_seq_id, "Starting server log stream");
    let log_stream = stream::unfold((after_seq_id, cx.clone()), |(mut last_seq_id, cx)| async move {
        loop {
            let next_log = {
                let logs = context::<ServerLogs>(&cx);
                logs.read().await.page_after(last_seq_id, 1).into_iter().next()
            };

            if let Some(data) = next_log {
                if data.seq_id > last_seq_id.saturating_add(1) {
                    tracing::warn!(
                        after_seq_id = last_seq_id,
                        next_seq_id = data.seq_id,
                        "Log buffer no longer contains every event"
                    );
                }
                trace!(?data, "Sending server log event");
                last_seq_id = data.seq_id;

                let line = ansi_to_html(&data.line);

                let event = sse::Event::new().id(data.seq_id.to_string()).event("datastar-patch-elements").data(format!(
                    "selector #server-log-lines\nmode append\nelements <div class=\"whitespace-pre-wrap\">{line}</div>"
                ));

                return Some((Ok(event), (last_seq_id, cx)));
            }

            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    });

    Ok(Sse::new(log_stream).keep_alive(KeepAlive::new()))
}

#[component]
async fn server_console(cx: &Cx) -> Result<impl View> {
    let logs = context::<ServerLogs>(cx);

    const DATASTAR_CONSOLE_PATCHING_SCRIPT: &str = r#"@get('/api/sse/server-logs?after=<AFTER_SEQ_ID>');
    (() => {
        let follow = true;
        requestAnimationFrame(() => { el.scrollTop = el.scrollHeight });
        el.addEventListener('scroll', () => { follow = el.scrollHeight - el.scrollTop - el.clientHeight <= 2 });
        new MutationObserver(() => { while (el.children.length > <MAX_LOG_LINES>) el.firstElementChild.remove();
        if (follow) el.scrollTop = el.scrollHeight }).observe(el, { childList: true })
    })()"#;

    let lines = logs.read().await.page_latest(1000);
    let seq_id = lines.last().map(|v| v.seq_id).unwrap_or_default();

    let datastar_script = DATASTAR_CONSOLE_PATCHING_SCRIPT
        .replacen("<AFTER_SEQ_ID>", &seq_id.to_string(), 1) //
        .replacen("<MAX_LOG_LINES>", &LogBuffer::DEFAULT_MAX_LINES.to_string(), 1);

    let lines: Vec<String> = lines.into_iter().map(|v| v.line).collect();

    Ok(view! {
        <div class="w-full bg-base-200 rounded-2xl p-2">
            <div
                data-init=(datastar_script)
                id="server-log-lines"
                class="w-full h-150 overflow-y-auto bg-base-100 rounded-2xl font-mono whitespace-pre-wrap px-2 flex-col"
            >
                for line in lines {
                    <div class="whitespace-pre-wrap">ansi(text: line.as_str())</div>
                }
            </div>
        </div>
    })
}
