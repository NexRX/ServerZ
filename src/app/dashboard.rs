use crate::components::prelude::*;
use crate::dayz::{self, DayZRuntimeState};
use crate::download::Downloader;
use crate::guard::Guard as _;
use crate::steam::Steam;
use anyhow::bail;
use topcoat::router::error::RedirectError;
use topcoat::runtime::{Event, connected, procedure};
use topcoat::view::{attributes, class, emit, live};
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
        if !connected(cx) { // Required to end initial render and start stream
            let lifecycle = {
                let guard = lifecycle.borrow();
                *guard
            };
            return emit! { button(disabled: !lifecycle.is_stopped(), "Start") }
        }

        loop {
            lifecycle.changed().await?;
            let lifecycle = {
                let guard = lifecycle.borrow_and_update();
                *guard
            };
            emit! { button(disabled: !lifecycle.is_stopped(), "Start") }?;
        }
    })
}

#[procedure]
async fn install_server(cx: &Cx) -> Result<()> {
    let steam = dashboard_guard(cx).await?;
    let state = (*context::<DayZRuntimeState>(cx)).clone();
    state.lifecycle.send(dayz::Lifecycle::Installing)?;

    let dl = steam.download_app(dayz::SERVER_APPID, dayz::SERVER_PATH);
    let mut sub = dl.subscribe();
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

    match dl.start(cx).await {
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
    let install_events = state.install_events.subscribe();

    Ok(live! {
        if !connected(cx) {
            let lifecycle = {
                let guard = lifecycle.borrow_and_update();
                *guard
            };
            return emit! {
                button(
                    disabled: !lifecycle.is_uninstalled(),
                    attrs: attributes!(
                        @click=$(async |_e: Event| {
                            install_server().await;
                        })
                    ),
                    "Install"
                )
            };
        }

        loop {
            lifecycle.changed().await?;
            let lifecycle = {
                let guard = lifecycle.borrow_and_update();
                *guard
            };

            emit! {
                button(
                    disabled: !lifecycle.is_uninstalled(),
                    attrs: attributes!(
                        @click=$(async |_e: Event| {
                            install_server().await;
                        })
                    ),
                    "Install"
                )

                <div class=(class!("toast", "hidden" if !lifecycle.is_installing()))>
                    <div
                        class=(class!(
                            "alert",
                            "alert-info" if lifecycle.is_installing(),
                            "alert-info" if lifecycle.is_stopped(),
                        ))
                    >
                        <span>"Installing"</span>
                        download_progress(watch: install_events.clone())
                    </div>
                </div>
            }?;
        }
    })
}
