pub mod dashboard;
pub mod settings;

pub use dashboard::*;
pub use settings::*;
use tracing::instrument;

use crate::{
    app::api::auth::me, components::link::link, dayz::Server, db::Singleton as _, ensure, guard::Guard as _,
    steam::Steam, tw, user::Role,
};
use topcoat::{
    Result,
    context::{Cx, memoize},
    router::{Href, Slot, href, layout},
    view::{AttributeValueViewParts, View, attributes, class, component, view},
};

#[memoize(as_ref)]
async fn server_guard(cx: &Cx) -> topcoat::Result<Server> {
    ensure!(me(cx).await?.role == Role::Owner, "Non-owner attempting to access server");
    Steam::require(cx).await?;
    Ok(Server::fetch(cx).await?)
}

pub fn default_ref<'a>() -> Href<launcher_page, (), (), &'a str> {
    href!(launcher_page)
}

const SUCCESS_CHECK_ELEMENT: &str =
    r#"<div class="iconify solar--check-circle-bold-duotone text-success text-2xl anim-success-circle"></div>"#;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum ServerPage {
    Dashboard,
    Launcher,
    Config,
    Mods,
}

impl ServerPage {
    pub fn to_display_name(self) -> &'static str {
        match self {
            Self::Dashboard => dashboard::PAGE_DISPLAY_NAME,
            Self::Launcher => launcher::PAGE_DISPLAY_NAME,
            Self::Config => config::PAGE_DISPLAY_NAME,
            Self::Mods => mods::PAGE_DISPLAY_NAME,
        }
    }

    pub fn to_iconify(self) -> &'static str {
        match self {
            Self::Dashboard => tw!("solar--play-bold-duotone"),
            Self::Launcher => tw!("solar--rocket-2-bold-duotone"),
            Self::Config => tw!("solar--columns-3-cog-bold-duotone"),
            Self::Mods => tw!("solar:widget-2-bold-duotone"),
        }
    }

    #[instrument(level = "Debug", skip_all, ret, err)]
    pub fn from_current(cx: &Cx) -> Result<Self> {
        if href!(dashboard_page).is_current(cx) {
            return Ok(Self::Dashboard);
        };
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
async fn server_layout(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <main class="mx-auto px-4 py-4 flex flex-col gap-4 max-w-7xl">
            <navbar class="navbar bg-base-100 shadow-sm w-full">
                <ul
                    tabindex="-1"
                    class="menu menu-sm dropdown-content bg-base-200 rounded-box z-1 mt-3 p-2 shadow flex w-full flex-row gap-4"
                >
                    nav_link(href: href!(dashboard_page), page: ServerPage::Dashboard)
                    nav_link(href: href!(launcher_page), page: ServerPage::Launcher)
                    nav_link(
                        href: href!(settings_config_page),
                        page: ServerPage::Config
                    )
                    nav_link(href: href!(settings_mods_page), page: ServerPage::Mods)
                </ul>
            </navbar>
            (slot)
        </main>
    })
}

#[component]
async fn nav_link<T, P, Q, F>(cx: &Cx, href: Href<T, P, Q, F>, page: ServerPage) -> Result<impl View>
where
    T: topcoat::router::HrefTarget,
    P: topcoat::router::HrefParams,
    Q: topcoat::router::HrefQueries,
    F: std::fmt::Display,
    Href<T, P, Q, F>: AttributeValueViewParts + Send,
{
    let current = ServerPage::from_current(cx)?;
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
