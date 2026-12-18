use crate::components::prelude::*;
use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, view},
};

#[page]
pub async fn settings_page(cx: &Cx) -> Result<impl View> {
    super::server_guard(cx).await?;

    Ok(view! {
        <main class="mx-auto px-4 py-4 flex flex-col gap-4">
            // Server Menubar
            <div
                class="flex flex-row bg-base-200 rounded-2xl w-full gap-4 p-2 items-center"
            ></div>
        </main>
    })
}
