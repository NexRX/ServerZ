use crate::dayz::{self, ServerStateStoreFields};
use crate::download::Downloader;
use crate::guard::Guard as _;
use crate::steam::{self, Steam};
use crate::{components::prelude::*, dayz::ServerState};
use reactive_graph::owner::Owner;
use reactive_graph::traits::{GetUntracked, ReadUntracked, ToStream as _};
use reactive_stores::Store;
use tokio::sync::watch;
use tokio_stream::StreamExt as _;
use topcoat::router::error::RedirectError;
use topcoat::runtime::{Event, connected, procedure, shard, signal};
use topcoat::view::{attributes, class, emit, live};
use topcoat::{
    Result,
    context::{Cx, context},
    router::page,
    view::{View, component, view},
};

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
            backend_progress()
            <button>"Start"</button>
        </main>
    })
}

#[component]
async fn start_btn(cx: &Cx) -> Result<impl View> {
    let state = *context::<Store<ServerState>>(cx);
    Ok(live! {
        let field = state.installed();

        if !connected(cx) { // Required to end initial render and start stream
            let installed = field.get_untracked();
            return emit! { button(disabled: !installed, "Start...") }
        }

        let owner = Owner::new();
        let mut updates = std::pin::pin!(owner.with(|| field.to_stream()));

        while let Some(installed) = updates.next().await {
            emit! { button(disabled: !installed, "Start...") }?;
        }
        emit! { button("Start..") }
    })
}

#[component]
async fn install_btn(cx: &Cx) -> Result<impl View> {
    let steam = dashboard_guard(cx).await?;

    let state = *context::<Store<ServerState>>(cx);
    let installing = signal(cx, || false);
    let installed = state.installed().get_untracked();

    let dayz_server_dl = steam.download_app(dayz::SERVER_APPID, dayz::SERVER_PATH);
    let recv = dayz_server_dl.subscribe();

    Ok(view! {
        button(
            disabled: installed,
            attrs: attributes!(
                @click=$(async |_e: Event| {
                    installing.set(true);
                })
            ),
            "Install"
        )

        <div class=(class!("toast", "hidden" if !installing.get()))>
            <div class=(class!("alert", "alert-info" if installing.get()))>
                <span>"Installing"</span>
                download_progress(
                    start: installing,
                    show_progress_as_bytes: false,
                    downloader: dayz_server_dl
                )
            </div>
        </div>
    })
}
