pub mod config;
pub mod launcher;
pub mod mods;

pub use config::*;
pub use launcher::*;
pub use mods::*;
use tracing::instrument;

use crate::components::prelude::*;
use topcoat::{
    Result,
    context::Cx,
    router::{Href, Slot, href, layout, request::uri},
    view::{AttributeValueViewParts, View, attributes, class, component, view},
};

pub fn default_ref<'a>() -> Href<launcher_page, (), (), &'a str> {
    href!(launcher_page)
}

const SUCCESS_CHECK_ELEMENT: &str =
    r#"<div class="iconify solar--check-circle-bold-duotone text-success text-2xl anim-success-circle"></div>"#;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum SettingsPage {
    Launcher,
    Config,
    Mods,
}

impl SettingsPage {
    pub fn to_display_name(self) -> &'static str {
        match self {
            SettingsPage::Launcher => launcher::PAGE_DISPLAY_NAME,
            SettingsPage::Config => config::PAGE_DISPLAY_NAME,
            SettingsPage::Mods => mods::PAGE_DISPLAY_NAME,
        }
    }

    pub fn to_iconify(self) -> &'static str {
        match self {
            SettingsPage::Launcher => tw!("solar--rocket-2-bold-duotone"),
            SettingsPage::Config => tw!("solar--columns-3-cog-bold-duotone"),
            SettingsPage::Mods => tw!("solar:widget-2-bold-duotone"),
        }
    }

    #[instrument(level = "Debug", skip_all, ret, err)]
    pub fn from_current(cx: &Cx) -> Result<Self> {
        if href!(launcher_page).is_current(cx) {
            return Ok(Self::Launcher);
        };
        if href!(settings_config_page).is_current(cx) {
            return Ok(Self::Config);
        };
        if href!(settings_mods_page).is_current(cx) {
            return Ok(Self::Mods);
        };

        crate::bail!("Current page is not a server settings page");
    }
}

#[layout]
async fn settings_config(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    let current = SettingsPage::from_current(cx)?;

    Ok(view! {
        <main class="mx-auto px-4 py-4 flex flex-col gap-4 max-w-7xl">
            breadcrumbs(
                breadcrumb(href: href!(super::dashboard_page), "Dashboard")
                breadcrumb(href: href!(settings_config_page), "Settings")
                breadcrumb_raw(href: uri(cx).to_string(), (current.to_display_name()))
            )
            <navbar class="navbar bg-base-100 shadow-sm w-full">
                <ul
                    tabindex="-1"
                    class="menu menu-sm dropdown-content bg-base-200 rounded-box z-1 mt-3 p-2 shadow flex w-full flex-row gap-4"
                >
                    nav_link(href: href!(launcher_page), page: SettingsPage::Launcher)
                    nav_link(
                        href: href!(settings_config_page),
                        page: SettingsPage::Config
                    )
                    nav_link(href: href!(settings_mods_page), page: SettingsPage::Mods)
                </ul>
            </navbar>
            (slot)
        </main>
    })
}

#[component]
async fn nav_link<T, P, Q, F>(cx: &Cx, href: Href<T, P, Q, F>, page: SettingsPage) -> Result<impl View>
where
    T: topcoat::router::HrefTarget,
    P: topcoat::router::HrefParams,
    Q: topcoat::router::HrefQueries,
    F: std::fmt::Display,
    Href<T, P, Q, F>: AttributeValueViewParts + Send,
{
    let current = SettingsPage::from_current(cx)?;
    Ok(view! {
        link(
            attrs: attributes! {
                class=(class!(
                    "no-underline w-fit p-2 rounded-xl font-bold flex flex-row items-center text-md",
                    "hover:bg-base-300" if current != page,
                    "bg-primary" if current == page,
                ))
            },
            href: href,
            <div
                class=(class!(
                    "iconify solar--columns-3-cog-bold-duotone mr-1 text-xl",
                    page.to_iconify(),
                ))
            ></div>
            (page.to_display_name())
        )
    })
}
