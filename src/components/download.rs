use crate::components::progress::*;
use crate::components::{
    button::{ButtonType, button},
    fieldset::fieldset,
};
use crate::db::db;
use crate::download::{AnyReceiver, Download, DownloadEvent, DownloadId, HttpDownload};
use crate::html;
use crate::tw;
use derive_more::IsVariant;
use topcoat::Error;
use topcoat::context::{self, context};
use topcoat::runtime::{ProcedureSurrogate, Surrogated, TypedProcedure, signal};
use topcoat::view::EmitToken;
use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, Signal, connected},
    view::{Attributes, Child, View, attributes, class, component, live, view},
};

const PER_WRAPPER_CLASS: &str = tw!("flex flex-col");

#[derive(Debug, Copy, Clone, Default, IsVariant)]
pub enum DownloadProgressBtn {
    Enabled,
    #[default]
    EnabledForUndownloaded,
    Done,
    None,
}

#[component]
pub async fn downloader<DownloadProcedure>(
    cx: &Cx,
    id: DownloadId,
    procedure: DownloadProcedure,
    #[default]
    #[into]
    legend: &str,
    #[default]
    #[into]
    description: &str,
    #[default] start_button: DownloadProgressBtn,
    #[default]
    #[into]
    form_marker: Option<&str>,
) -> Result<impl View>
where
    DownloadProcedure: TypedProcedure<Args = (), Output = ()>
        + Surrogated<Surrogate = &'static ProcedureSurrogate<DownloadProcedure>>
        + Copy
        + Send
        + Sync
        + 'static,
{
    let start = signal(cx, || false);
    let form_warning = signal(cx, || false);
    let start_button = match start_button.is_enabled_for_undownloaded()
        && Download::get_by_id(&mut db(cx), id.to_pkey()).await.map(|v| v.is_downloaded).unwrap_or_default()
    {
        true => DownloadProgressBtn::Done,
        false if start_button.is_enabled_for_undownloaded() => DownloadProgressBtn::Enabled,
        false => start_button,
    };
    let download_events1 = Download::subscribe_by_id(cx, id).await.map_err(Error::from_anyhow)?;
    let download_events2 = Download::subscribe_by_id(cx, id).await.map_err(Error::from_anyhow)?;

    // Ok(live! {})
    Ok(view! {
        fieldset(
            legend: legend,
            label: description,
            bordered: true,
            error: form_warning.get(),
            class: "w-full",
            download_progress(watch: download_events1)
            if matches!(
                start_button,
                DownloadProgressBtn::Enabled | DownloadProgressBtn::Done,
            ) {
                start_btn(
                    watch: download_events2,
                    procedure: procedure,
                    form_marker: form_marker,
                    start: &start,
                    start_button: start_button,
                    form_warning: &form_warning
                )

                if form_warning.get() {
                    <p class="text-error text-sm" role="alert">
                        "Start & finish download before continuing"
                    </p>
                }
            }
        )
    })
}

#[component]
async fn start_btn<DownloadProcedure>(
    cx: &Cx,
    #[into] mut watch: AnyReceiver<DownloadEvent>,
    procedure: DownloadProcedure,
    form_marker: Option<&str>,
    start: &Signal<bool>,
    start_button: DownloadProgressBtn,
    form_warning: &Signal<bool>,
) -> Result<impl View>
where
    DownloadProcedure: TypedProcedure<Args = (), Output = ()>
        + Surrogated<Surrogate = &'static ProcedureSurrogate<DownloadProcedure>>
        + Copy
        + Send
        + Sync
        + 'static,
{
    Ok(live! {
        if !connected(cx) {
            // todo, see if can be replaced with return Ok(EmitToken) or return html!{}... if not then try emitting a daisyui skeleton
            return html! {
                button(
                    ty: ButtonType::Button,
                    disabled: start_button.is_done(),
                    attrs: attributes! {
                        class=(class!("mt-2"))
                        @click=$(async |_e: Event| {
                            form_warning.set(false);
                            procedure().await;
                        })
                        if start.get() || start_button.is_done() {
                            disabled="true"
                        }
                    },
                    match start_button.is_done() {
                        true => "Done ",
                        false => "Start ",
                    }
                    <input
                        type="checkbox"
                        class=(class!(
                            "checkbox checkbox-success checkbox-sm",
                            "invisible" if !start_button.is_done(),
                        ))
                        checked=(start_button.is_done().then_some("checked"))
                        value=(start_button.is_done().then_some("true"))
                        name=(form_marker)
                        required=(form_marker.is_some().then_some("true"))
                        @invalid=$(async |_e: Event| {
                            form_warning.set(true);
                        })
                    />
                )
            };
        }

        while let Some(event) = watch.recv_latest().await {
            let completed = event.is_completed();
            let btn_disabled = !(event.is_uninitialized() || event.is_failed())
                || completed
                || start_button.is_done();

            html! {
                button(
                    ty: ButtonType::Button,
                    disabled: btn_disabled,
                    attrs: attributes! {
                        class=(class!("mt-2"))
                        @click=$(async |_e: Event| {
                            form_warning.set(false);
                            procedure().await;
                        })
                        if start.get() || start_button.is_done() {
                            disabled="true"
                        }
                    },
                    match completed || start_button.is_done() {
                        true => "Done ",
                        false => "Start ",
                    }
                    <input
                        type="checkbox"
                        class=(class!(
                            "checkbox checkbox-success checkbox-sm",
                            "invisible" if !(completed || start_button.is_done()),
                        ))
                        checked=((completed || start_button.is_done()).then_some(
                            "checked",
                        ))
                        value=((completed || start_button.is_done()).then_some("true"))
                        name=(form_marker)
                        required=(form_marker.is_some().then_some("true"))
                        @invalid=$(async |_e: Event| {
                            form_warning.set(true);
                        })
                    />
                )
            }?;
        };
        Ok(EmitToken)
    })
}
