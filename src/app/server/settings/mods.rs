use crate::{
    anyhow,
    app::server::{self, SUCCESS_CHECK_ELEMENT},
    components::prelude::*,
    dayz::{Base64Image, Mod},
    db::db,
    ensure, html,
};
use constcat::concat;
use garde::Validate;
use itertools::Itertools as _;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use server_z_macros::FormValidation;
use topcoat::{
    Error, Result,
    context::Cx,
    datastar::{ElementPatchMode, PatchElements},
    router::{content::Form, href, page, route},
    runtime::{Event, connected, shard, signal},
    view::{View, attributes, class, component, error_boundary, live, suspense, view},
};
use tracing::instrument;

pub const PAGE_DISPLAY_NAME: &str = "Mods";

const MODS_SUCCESS_ELEMENT_ID: &str = "mods-success-patch";

#[derive(Debug, JsonSchema, Validate, FormValidation, Serialize, Deserialize, Hash)]
pub struct ModDefinition {
    /// Should be a workshop id
    #[garde(skip)]
    pub id: String,
    #[garde(skip)]
    pub server_only: bool,
}

#[derive(Debug, Deserialize)]
struct ModDefinitions {
    mods: String,
}

#[instrument(level = "info", skip(cx), ret, err)]
#[route(PATCH "/api/server/settings/mods/add")]
async fn patch_mod_add(cx: &Cx, Form(input): Form<ModDefinitions>) -> Result<PatchElements> {
    let server = server::server_guard(cx).await?;
    let mods: Vec<ModDefinition> =
        serde_json::from_str(&input.mods).map_err(|error| anyhow!("Invalid mod list: {error}"))?;

    if mods.is_empty() {
        return Err(anyhow!("Select at least one mod"));
    }

    let mod_ids = mods.iter().map(|v| v.id.parse::<u64>()).collect::<Result<Vec<_>, _>>()?;
    let details = SteamWorkshopFileDetails::request_all(mod_ids.as_slice())
        .await?
        .into_iter()
        .map(|detail| {
            mods.iter()
                .find(|&m| m.id == detail.publishedfileid)
                .ok_or_else(|| anyhow!("Mod details not found"))
                .map(|m| (detail, m.server_only))
        })
        .collect::<Result<Vec<_>, _>>()?;

    for (detail, server_only) in details {
        let id = detail.publishedfileid.parse::<u64>().map_err(|_| anyhow!("Invalid workshop id"))?;
        let thumbnail = Base64Image::from_url(&detail.preview_url).await.map_err(Error::from_anyhow)?;
        let tags = detail.tags_as_string();
        let file_size = detail.file_size.parse::<u64>()?;

        toasty::create!(Mod {
            id,
            server_only: server_only,
            display_name: detail.title,
            description: detail.description,
            time_created: detail.time_created,
            time_updated: detail.time_updated,
            tags,
            thumbnail,
            file_size,
            server_id: server.id
        })
        .exec(&mut db(cx))
        .await?;
    }

    let _ = server.state(cx).mods_added.send(());

    Ok(PatchElements::new(SUCCESS_CHECK_ELEMENT)
        .selector(concat!("#", MODS_SUCCESS_ELEMENT_ID))
        .mode(ElementPatchMode::Inner))
}

#[page]
pub async fn settings_mods_page(cx: &Cx) -> Result<impl View> {
    server::server_guard(cx).await?;

    let mod_add_id = signal(cx, String::new);

    Ok(view! {
        fieldset(
            legend: "Mod List",
            bordered: true,
            server_mods()

            input(
                legend: "New Workshop Mod",
                label: "Add a new mod from the steam workshop here",
                label_for: "add_id_or_link",
                control_width: InputControlWidth::Sm,
                horizontal: true,
                attrs: attributes!(
                    :value=$(mod_add_id.get())
                    @input=$(|e: Event| mod_add_id.set(e.target.value))
                )
            )
            <div class="mx-auto">
                suspense(
                    fallback: view! { <span class="loading loading-spinner mx-auto"></span> },
                    error_boundary(
                        fallback: |error| Ok(view! { <p>(error.to_string())</p> }),
                        mod_details(workshop_id_or_link: mod_add_id.get())
                    )
                )
            </div>
        )
    })
}

#[component]
async fn server_mods(cx: &Cx) -> Result<impl View> {
    let server = server::server_guard(cx).await?;
    let mut mods_added = server.state(cx).mods_added.subscribe();

    const DESC_LEN: usize = 200;
    Ok(live! {
        let is_connected = connected(cx);
        loop {
            *mods_added.borrow_and_update();

            let emitted = html! {
                <table class="table">
                    <thead>
                        <tr>
                            <th>"Dependacy Name"</th>
                            <th>"Description"</th>
                            <th>"File Size"</th>
                            <th>"Server Only"</th>
                            <th></th>
                        </tr>
                    </thead>
                    <tbody>
                        for m in &server.mods {
                            <tr data-mod-row="true" data-mod-id=(m.id)>
                                <th>
                                    <div class="flex items-center gap-3">
                                        <div class="avatar">
                                            <div class="mask mask-squircle h-12 w-12">
                                                <img
                                                    src=(m.thumbnail.clone().into_src_data_url())
                                                    alt="Avatar Tailwind CSS Component"
                                                />
                                            </div>
                                        </div>
                                        <div>
                                            <a
                                                class="hover:underline"
                                                href=(format!(
                                                    "https://steamcommunity.com/sharedfiles/filedetails/?id={}",
                                                    m.id,
                                                ))
                                            >
                                                (&m.display_name)
                                                " "
                                                <span class="iconify text-sm solar--link-bold-duotone"></span>
                                            </a>
                                            <div class="text-sm opacity-50">
                                                (m.tags.iter().join(", "))
                                            </div>
                                        </div>
                                    </div>
                                </th>
                                <td>
                                    (if let Some(description) = &m.description {
                                        if description.chars().count() > DESC_LEN {
                                            format!(
                                                "{}…",
                                                description.chars().take(DESC_LEN).collect::<String>(),
                                            )
                                        } else {
                                            description.clone()
                                        }
                                    } else {
                                        "<No Description>".to_string()
                                    })
                                </td>
                                <td>(human_readable_bytes(&format!("{}", m.file_size)))</td>
                                <td>
                                    <input
                                        type="checkbox"
                                        data-server-only="true"
                                        class="checkbox mx-auto"
                                    />
                                </td>
                            </tr>
                        }
                    </tbody>
                </table>
                if server.mods.is_empty() {
                    <div class="text-sm opacity-50 mx-auto w-fit">"No mods"</div>
                }
            }?;

            if !is_connected {
                return Ok(emitted);
            }
            mods_added.changed().await?;
        }
    })
}

#[shard]
async fn mod_details(cx: &Cx, workshop_id_or_link: String) -> Result<impl View> {
    server::server_guard(cx).await?;

    let id = workshop_id_or_link
        .parse::<u64>()
        .ok()
        .or_else(|| {
            workshop_id_or_link.split_once('?').and_then(|(_, query)| {
                query
                    .split('&')
                    .filter_map(|param| param.split_once('='))
                    .find_map(|(key, value)| (key == "id").then(|| value.parse::<u64>().ok()).flatten())
            })
        })
        .ok_or_else(|| anyhow!("Enter a valid workshop id or link"))?;

    let has_mod_already = server::server_guard(cx).await?.mods.iter().any(|m| m.id == id);

    let main = SteamWorkshopFileDetails::request(id).await?;
    let dependencies = SteamWorkshopFileDetails::dependencies(id).await?;

    Ok(view! {
        if !has_mod_already {
            <form
                class="flex flex-col gap-4 pt-4"
                data-on:submit__prevent=((
                    "const mods = Array.from(el.querySelectorAll('[data-mod-row]'))",
                    ".filter((row) => { const selected = row.querySelector('[data-mod-select]'); return !selected || selected.checked; })",
                    ".map((row) => ({id: row.dataset.modId, server_only: row.querySelector('[data-server-only]').checked}));",
                    "el.querySelector('[name=mods]').value = JSON.stringify(mods);",
                    "@patch('",
                    href!(patch_mod_add),
                    "', {contentType: 'form'})",
                ))
            >
                <input type="hidden" name="mods" value="" />
                mod_card(is_main: true, details: main)
                mod_deps(details: dependencies)
                button(
                    ty: ButtonType::Submit,
                    attrs: attributes! {
                        data-on:click=(format!(
                            "document.getElementById('{MODS_SUCCESS_ELEMENT_ID}')?.replaceChildren()",
                        ))
                    },
                    class: "ml-auto w-72",
                    "Add"
                    <div class="iconify solar--add-bold-duotone"></div>
                    <div id=(MODS_SUCCESS_ELEMENT_ID)></div>
                )
            </form>
        } else {
            <div class="text-sm opacity-50">"Mod is added to server"</div>
        }
    })
}

#[component]
async fn mod_card(cx: &Cx, #[default] is_main: bool, details: SteamWorkshopFileDetails) -> Result<impl View> {
    const DESC_LEN: usize = 200;

    Ok(view! {
        <div
            data-mod-row="true"
            data-mod-id=(details.publishedfileid.clone())
            class=(class!("card bg-base-100 w-96 shadow-sm", "mx-auto" if is_main))
        >
            <figure>
                <img src=(details.preview_url) alt="Mod Preview" class="h-64" />
            </figure>
            <div class="card-body">
                <h2 class="card-title">
                    <a
                        class="hover:underline"
                        href=(format!(
                            "https://steamcommunity.com/sharedfiles/filedetails/?id={}",
                            details.publishedfileid,
                        ))
                    >
                        (details.title)
                        " "
                        <span class="iconify text-sm solar--link-bold-duotone"></span>
                    </a>
                </h2>
                <p>
                    (if details.description.chars().count() > DESC_LEN {
                        format!(
                            "{}…",
                            details
                                .description
                                .chars()
                                .take(DESC_LEN)
                                .collect::<String>(),
                        )
                    } else {
                        details.description.clone()
                    })
                </p>
                <div class="card-actions justify-end">
                    <label class="label cursor-pointer gap-2">
                        <span class="label-text">"Server only"</span>
                        <input
                            type="checkbox"
                            data-server-only="true"
                            class="checkbox"
                        />
                    </label>
                </div>
            </div>
        </div>
    })
}
#[component]
async fn mod_deps(cx: &Cx, details: Vec<SteamWorkshopFileDetails>) -> Result<impl View> {
    const DESC_LEN: usize = 200;
    let is_no_deps = details.is_empty();

    Ok(view! {
        <div class="overflow-x-auto">
            <table class="table">
                <thead>
                    <tr>
                        <th>
                            <label>
                                <input
                                    type="checkbox"
                                    class="checkbox"
                                    checked=(true)
                                    data-on:change="el.closest('table')?.querySelectorAll('[data-mod-select]').forEach((checkbox) => checkbox.checked = el.checked)"
                                />
                            </label>
                        </th>
                        <th>"Dependacy Name"</th>
                        <th>"Description"</th>
                        <th>"File Size"</th>
                        <th>"Server Only"</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    for dep in details {
                        <tr
                            data-mod-row="true"
                            data-mod-id=(dep.publishedfileid.clone())
                        >
                            <th>
                                <label>
                                    <input
                                        type="checkbox"
                                        class="checkbox"
                                        checked=(true)
                                        data-mod-select="true"
                                    />
                                </label>
                            </th>
                            <td>
                                <div class="flex items-center gap-3">
                                    <div class="avatar">
                                        <div class="mask mask-squircle h-12 w-12">
                                            <img src=(dep.preview_url) alt="Mod preview (Dependacy)" />
                                        </div>
                                    </div>
                                    <div>
                                        <a
                                            class="hover:underline"
                                            href=(format!(
                                                "https://steamcommunity.com/sharedfiles/filedetails/?id={}",
                                                dep.publishedfileid,
                                            ))
                                        >
                                            (dep.title)
                                            " "
                                            <span class="iconify text-sm solar--link-bold-duotone"></span>
                                        </a>
                                        <div class="text-sm opacity-50">
                                            (dep.tags.into_iter().map(|v| v.tag).join(", "))
                                        </div>
                                    </div>
                                </div>
                            </td>
                            <td>
                                (if dep.description.chars().count() > DESC_LEN {
                                    format!(
                                        "{}…",
                                        dep.description.chars().take(DESC_LEN).collect::<String>(),
                                    )
                                } else {
                                    dep.description.clone()
                                })
                            </td>
                            <td>(human_readable_bytes(&dep.file_size))</td>
                            <td>
                                <input
                                    type="checkbox"
                                    data-server-only="true"
                                    class="checkbox mx-auto"
                                />
                            </td>
                        </tr>
                    }
                </tbody>
            </table>
            if is_no_deps {
                <div class="text-sm opacity-50 mx-auto w-fit">"No dependencies"</div>
            }
        </div>
    })
}

fn human_readable_bytes(bytes: &str) -> String {
    let Ok(bytes) = bytes.parse::<u64>() else {
        return bytes.to_owned();
    };

    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;

    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }

    if unit == 0 { format!("{bytes} {}", UNITS[unit]) } else { format!("{size:.1} {}", UNITS[unit]) }
}

#[derive(Debug, Deserialize)]
pub struct SteamWorkshopApi {
    pub response: SteamWorkshopResponse,
}

#[allow(unused)]
#[derive(Debug, Deserialize)]
pub struct SteamWorkshopResponse {
    pub result: u32,
    pub resultcount: u32,
    pub publishedfiledetails: Vec<SteamWorkshopFileDetails>,
}

#[allow(unused)]
#[derive(Debug, Clone, Deserialize)]
pub struct SteamWorkshopFileDetails {
    pub publishedfileid: String,
    pub result: u32,
    pub creator: String,
    pub creator_app_id: u32,
    pub consumer_app_id: u32,
    pub filename: String,
    pub file_size: String,
    pub file_url: String,
    pub hcontent_file: String,
    pub preview_url: String,
    pub hcontent_preview: String,
    pub title: String,
    pub description: String,
    pub time_created: u64,
    pub time_updated: u64,
    pub visibility: u32,
    pub banned: u32,
    pub ban_reason: String,
    pub subscriptions: u64,
    pub favorited: u64,
    pub lifetime_subscriptions: u64,
    pub lifetime_favorited: u64,
    pub views: u64,
    pub tags: Vec<SteamWorkshopTag>,
}

impl SteamWorkshopFileDetails {
    #[instrument(level = "debug", ret, err)]
    pub async fn request_all(ids: &[u64]) -> Result<Vec<Self>> {
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let id = ids.iter().map(|v| v.to_string()).collect_vec();

        let publishedfileids =
            id.iter().enumerate().map(|(i, v)| (format!("publishedfileids[{i}]"), v.to_string())).collect_vec();

        let mut form = Vec::new();
        form.push(("itemcount".to_string(), ids.len().to_string()));
        for publishedfileid in publishedfileids {
            form.push(publishedfileid);
        }

        let response = reqwest::Client::new()
            .post("https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/")
            .form(&form)
            .send()
            .await?
            .error_for_status()
            .map_err(|err| {
                if err.is_decode() {
                    anyhow!("Enter a valid workshop id or link")
                } else {
                    anyhow!("{}", err.to_string())
                }
            })?;

        let details = response
            .json::<SteamWorkshopApi>()
            .await
            .map_err(|_| anyhow!("No workshop mod found"))?
            .response
            .publishedfiledetails;

        ensure!(details.len() == ids.len(), "One or more IDs given don't exist in the steam workshop");

        Ok(details)
    }

    #[instrument(level = "debug", ret, err)]
    pub async fn request(id: u64) -> Result<Self> {
        let id = id.to_string();
        let response = reqwest::Client::new()
            .post("https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/")
            .form(&[("itemcount", "1"), ("publishedfileids[0]", id.as_str())])
            .send()
            .await?
            .error_for_status()
            .map_err(|err| {
                if err.is_decode() {
                    anyhow!("Enter a valid workshop id or link")
                } else {
                    anyhow!("{}", err.to_string())
                }
            })?;

        response
            .json::<SteamWorkshopApi>()
            .await
            .map_err(|_| anyhow!("No workshop mod found"))?
            .response
            .publishedfiledetails
            .pop()
            .ok_or_else(|| anyhow!("No workshop mod found"))
    }

    #[instrument(level = "debug", ret, err)]
    pub async fn dependencies(id: u64) -> Result<Vec<Self>> {
        let page = reqwest::Client::new()
            .get(format!("https://steamcommunity.com/sharedfiles/filedetails/?id={id}"))
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        // Match the RequiredItems region inspected by the original curl pipeline.
        let Ok(required_items) = page
            .find("RequiredItems")
            .map(|start| &page[start..])
            .ok_or_else(|| anyhow!("Steam Workshop page has no RequiredItems section"))
        else {
            return Ok(vec![]);
        };
        let section = required_items.lines().take(31).collect::<Vec<_>>().join("\n");

        let mut ids = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut remaining = section.as_str();
        while let Some(link_start) = remaining.find("filedetails/?id=") {
            remaining = &remaining[link_start + "filedetails/?id=".len()..];
            let digits: String = remaining.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(dependency_id) = digits.parse::<u64>()
                && dependency_id != id
                && seen.insert(dependency_id)
            {
                ids.push(dependency_id);
            }
        }

        let mut dependencies = Vec::with_capacity(ids.len());
        for dependency_id in ids {
            dependencies.push(Self::request(dependency_id).await?);
        }
        Ok(dependencies)
    }

    pub fn tags_as_string(&self) -> Vec<String> {
        self.tags.clone().into_iter().map(|v| v.tag).collect()
    }
}

#[allow(unused)]
#[derive(Debug, Clone, Deserialize)]
pub struct SteamWorkshopTag {
    pub tag: String,
}

#[allow(unused)]
#[derive(Debug, Clone, Deserialize)]
pub struct SteamWorkshopMod {
    pub main: SteamWorkshopFileDetails,
    pub dependencies: Vec<SteamWorkshopFileDetails>,
}
