use crate::dayz::ServerStateStoreFields;
use crate::guard::Guard as _;
use crate::steam::Steam;
use crate::{components::prelude::*, dayz::ServerState};
use reactive_graph::owner::Owner;
use reactive_graph::traits::{GetUntracked, ReadUntracked, ToStream as _};
use reactive_stores::Store;
use tokio::sync::watch;
use tokio_stream::StreamExt as _;
use topcoat::runtime::connected;
use topcoat::view::{emit, live};
use topcoat::{
    Result,
    context::{Cx, context},
    router::page,
    view::{View, component, view},
};

#[page]
pub async fn dashboard_page(cx: &Cx) -> Result<impl View> {
    let _steam = Steam::require(cx).await?;

    Ok(view! {
        <main class="mx-auto max-w-2xl px-4 py-16">
            "dashboard"
            start_btn()
            install_btn()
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
    Ok(view! { button("Install") })
}
