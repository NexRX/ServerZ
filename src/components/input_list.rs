use serde::{Deserialize, Deserializer, de::Error as _};
use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, expr, signal},
    view::{Attributes, View, class, component, element_id, view},
};

use super::input::InputType;

/// Deserializes an `input_list` field from Topcoat requests
pub fn deserialize_input_list<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum WireValue {
        Array(Vec<String>),
        FormField(String),
    }

    match WireValue::deserialize(deserializer)? {
        WireValue::Array(items) => Ok(items),
        WireValue::FormField(json) => serde_json::from_str(&json).map_err(D::Error::custom),
    }
}

/// An ordered DaisyUI list with a single editor for adding or editing items.
#[component]
pub async fn input_list(
    cx: &Cx,
    #[default] value: Vec<String>,
    #[default] ty: InputType,
    #[default]
    #[into]
    name: Option<&str>,
    #[default]
    #[into]
    legend: Option<&str>,
    #[default]
    #[into]
    hint: Option<&str>,
    #[default] min_items: usize,
    #[default]
    #[into]
    max_items: Option<usize>,
    #[default] unique: bool,
    #[default] mut attrs: Attributes,
    #[default] mut inner_attrs: Attributes,
) -> Result<impl View> {
    let id = element_id(cx);
    let error_id = element_id(cx);
    let items = signal(cx, || value.clone());
    // Row buttons carry their one-based position as a string. Empty means a new item.
    let editing = signal(cx, String::new);
    let pending = signal(cx, || false);
    let draft_error = signal(cx, String::new);
    let min_message = format!("Add at least {min_items} {}.", if min_items == 1 { "item" } else { "items" });
    let max = max_items.unwrap_or(usize::MAX);
    let max_message = format!("Use no more than {max} items.");
    let payload = expr!({
        let list = items.get();
        raw!("cx.hydrate(JSON.stringify(${list}.dehydrate().v))", serde_json::to_string(&list).unwrap())
    });
    let list_error = expr!({
        let list = items.get();
        let duplicate = if unique {
            let list_for_unique = list.clone();
            raw!(
                "cx.hydrate(new Set(${list_for_unique}.dehydrate().v).size !== Number(${list_for_unique}.len()))",
                list_for_unique.iter().collect::<std::collections::HashSet<_>>().len() != list_for_unique.len()
            )
        } else {
            false
        };
        if list.len() < min_items {
            min_message.clone()
        } else if list.len() > max {
            max_message.clone()
        } else if duplicate {
            "Remove or edit duplicate items.".to_owned()
        } else {
            "".to_owned()
        }
    });
    let error = expr!(if draft_error.get().is_empty() { list_error.clone() } else { draft_error.get() });
    let on_input = expr!(|e: Event| {
        let text = e.target.value;
        let row = editing.get();
        let active =
            if row.is_empty() { raw!("cx.hydrate(document.getElementById(${id}).hasDraft)", false) } else { true };
        pending.set(active);
        let native = raw!("cx.hydrate(document.getElementById(${id}).itemError())", String::new());
        let list = items.get();
        let full = if row.is_empty() { list.len() >= max } else { false };
        let duplicate = if unique {
            raw!(
                "cx.hydrate(${list}.dehydrate().v.some((v, i) => i + 1 !== Number(${row}) && v === String(${text})))",
                false
            )
        } else {
            false
        };
        draft_error.set(if !active {
            "".to_owned()
        } else if !native.is_empty() {
            native
        } else if text.trim().is_empty() {
            "Enter a value.".to_owned()
        } else if full {
            max_message.clone()
        } else if duplicate {
            "This item is already in the list.".to_owned()
        } else {
            "".to_owned()
        });
    });
    let on_invalid = expr!(|_e: Event| {
        draft_error.set(raw!("cx.hydrate(document.getElementById(${id}).draft.validationMessage)", String::new()));
    });
    let on_click = expr!(|e: Event| {
        let action = e.target.name;
        if action.is_empty() {
            return;
        }
        let editor_action = if action == "save" { true } else { action == "cancel" };
        if editor_action {
            let _row = editing.get();
            if action == "save" {
                raw!("document.getElementById(${id}).validate();", ());
                if !pending.get() {
                    draft_error.set("Enter a value.".to_owned());
                }
                if !draft_error.get().is_empty() {
                    raw!("document.getElementById(${id}).draft.focus();", ());
                    return;
                }
                let _list = items.get();
                items.set(raw!(
                    "cx.hydrate(document.getElementById(${id}).change(${_list}.dehydrate(), 'save', Number(${_row})))",
                    Vec::<String>::new()
                ));
            }
            editing.set("".to_owned());
            pending.set(false);
            draft_error.set("".to_owned());
            raw!("document.getElementById(${id}).finish(Number(${_row}));", ());
        } else if !pending.get() {
            let row = e.target.value;
            let _list = items.get();
            if action == "edit" {
                editing.set(row.clone());
                raw!("document.getElementById(${id}).edit(${_list}.dehydrate().v[Number(${row}) - 1]);", ());
            } else {
                items.set(raw!(
                    "cx.hydrate(document.getElementById(${id}).change(${_list}.dehydrate(), String(${action}), Number(${row})))",
                    Vec::<String>::new()
                ));
            }
        }
    });
    let is_password = ty.to_class().eq_ignore_ascii_case("password");

    for key in ["name", "form", "type", "value", "required", "disabled", "readonly"] {
        inner_attrs.remove(key);
    }
    let control_class = class!(
        if ty == InputType::TextArea { "textarea" } else { "input" },
        "w-full aria-invalid:border-error",
        inner_attrs.remove("class"),
    );
    let fieldset_class = class!("fieldset gap-2", attrs.remove("class"));

    Ok(view! {
        <serverz-input-list
            id=(&id)
            class="block"
            @click=(on_click)
            @listreset=$(|_e: Event| {
                items.set(value.clone());
                editing.set("".to_owned());
                pending.set(false);
                draft_error.set("".to_owned());
            })
            :data-validity=$(if pending.get() {
                if draft_error.get().is_empty() {
                    "Save or cancel the current item before submitting.".to_owned()
                } else {
                    draft_error.get()
                }
            } else {
                list_error.clone()
            })
        >
            <fieldset class=(fieldset_class) (attrs)>
                if let Some(legend) = legend {
                    <legend class="fieldset-legend">(legend)</legend>
                }
                if let Some(hint) = hint {
                    <p class="text-base-content/70 whitespace-pre-line">(hint)</p>
                }
                <input type="hidden" name=(name) :value=(payload)>
                <fieldset :disabled=$(pending.get())>
                    <ol class="list-decimal space-y-1 pl-6">
                        for item in &value {
                            input_list_row(
                                text: if is_password {
                                    "••••••••"
                                } else {
                                    item.as_str()
                                }
                            )
                        }
                    </ol>
                </fieldset>
                <p class="text-base-content/70" :hidden=$(!items.get().is_empty())>
                    "No items yet."
                </p>
                <template>input_list_row()</template>
                <label class="flex flex-col gap-1">
                    <span class="label">
                        $(if editing.get().is_empty() {
                            "New item"
                        } else {
                            "Edit item "
                        })
                        $(editing.get())
                    </span>
                    if ty == InputType::TextArea {
                        <textarea
                            class=(control_class)
                            aria-describedby=(&error_id)
                            (inner_attrs)
                            :aria-invalid=$(if error.is_empty() {
                                "false"
                            } else {
                                "true"
                            })
                            @input=(on_input)
                            @invalid=(on_invalid)
                            disabled=(true)
                        ></textarea>
                    } else {
                        <input
                            type=(ty.to_class())
                            class=(control_class)
                            aria-describedby=(&error_id)
                            (inner_attrs)
                            :aria-invalid=$(if error.is_empty() {
                                "false"
                            } else {
                                "true"
                            })
                            @input=(on_input)
                            @invalid=(on_invalid)
                            @keydown=$(|e: Event| {
                                if e.is_composing {
                                    return;
                                }
                                if e.key == "Enter" {
                                    e.prevent_default();
                                    raw!("document.getElementById(${id}).save.click();", ());
                                }
                            })
                            disabled=(true)
                        >
                    }
                </label>
                <div class="flex flex-wrap gap-2">
                    <button
                        type="button"
                        class="btn btn-sm btn-primary"
                        name="save"
                        disabled=(true)
                    >
                        $(if editing.get().is_empty() { "Add" } else { "Save edit" })
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-ghost"
                        name="cancel"
                        :hidden=$(!pending.get())
                    >
                        "Cancel"
                    </button>
                </div>
                <p
                    id=(&error_id)
                    class="text-error whitespace-normal"
                    aria-live="polite"
                >
                    (error)
                </p>
            </fieldset>
        </serverz-input-list>
    })
}

#[component]
async fn input_list_row(cx: &Cx, #[default] text: &str) -> Result<impl View> {
    Ok(view! {
        <li class="list-row rounded-box bg-base-200 p-2">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <span
                    class="min-w-0 whitespace-pre-wrap wrap:anywhere"
                    data-list-text=""
                >
                    (text)
                </span>
                <div class="flex flex-wrap gap-1">
                    <button
                        type="button"
                        class="btn btn-xs cursor-pointer"
                        name="edit"
                        disabled=(true)
                    >
                        "Edit"
                    </button>
                    <button
                        type="button"
                        class="btn btn-xs btn-ghost text-error cursor-pointer"
                        name="delete"
                        disabled=(true)
                    >
                        "Delete"
                    </button>
                    <button
                        type="button"
                        class="iconify solar--arrow-down-outline text-lg cursor-pointer hover:solar--arrow-down-bold-duotone"
                        name="down"
                        aria-label="Move item down"
                        disabled=(true)
                    >
                        "Down"
                    </button>
                    <button
                        type="button"
                        class="iconify solar--arrow-up-outline text-lg cursor-pointer hover:solar--arrow-up-bold-duotone"
                        name="up"
                        aria-label="Move item up"
                        disabled=(true)
                    >
                        "Up"
                    </button>
                </div>
            </div>
        </li>
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use topcoat::{
        router::content::Form,
        view::{ViewExt, attributes},
    };

    #[derive(Debug, Deserialize)]
    struct Settings {
        #[serde(deserialize_with = "deserialize_input_list")]
        items: Vec<String>,
    }

    #[test]
    fn form_decodes_single_field_into_an_ordered_array() {
        let form =
            Form::<Settings>::from_bytes(b"items=%5B%22first%20%26%20second%22%2C%22line%5Cn2%22%2C%22%22%5D").unwrap();
        assert_eq!(form.items, ["first & second", "line\n2", ""]);
        assert!(Form::<Settings>::from_bytes(b"items=%5B%5D").unwrap().items.is_empty());
        assert!(Form::<Settings>::from_bytes(b"items=%5B42%5D").is_err());
        assert!(Form::<Settings>::from_bytes(b"items=plain+text").is_err());
    }

    #[test]
    fn json_can_still_send_an_array() {
        let settings: Settings = serde_json::from_str(r#"{"items":["one","two"]}"#).unwrap();
        assert_eq!(settings.items, ["one", "two"]);
    }

    #[tokio::test]
    async fn renders_a_textarea_with_unnamed_draft_and_escaped_payload() {
        let cx = &Cx::new();
        let html = view! {
            input_list(
                ty: InputType::TextArea,
                name: "items",
                value: vec!["<item>&\nnext".to_owned()],
                inner_attrs: attributes! { name="draft" required=(true) minlength="3" }
            )
        }
        .single()
        .await
        .unwrap()
        .render(cx);

        assert!(html.contains("<textarea"), "{html}");
        assert!(html.contains("minlength=\"3\""), "{html}");
        assert!(html.contains("type=\"hidden\" name=\"items\""), "{html}");
        assert!(html.contains("&lt;item&gt;&amp;"), "{html}");
        assert!(!html.contains("name=\"draft\"") && !html.contains(" required"), "{html}");
    }

    #[tokio::test]
    async fn renders_numeric_and_list_constraints() {
        let cx = &Cx::new();
        let html = view! {
            input_list(
                ty: InputType::Number,
                min_items: 1,
                max_items: 3usize,
                unique: true,
                inner_attrs: attributes! { min="0" step="0.5" }
            )
        }
        .single()
        .await
        .unwrap()
        .render(cx);

        for attr in [
            "type=\"number\"",
            "min=\"0\"",
            "step=\"0.5\"",
            "data-validity=\"Add at least 1 item.\"",
            "data-topcoat-bind:data-validity=",
            "value=\"[]\"",
            ".validate();",
            ".draft.focus();return;",
            ".finish(Number(",
        ] {
            assert!(html.contains(attr), "{attr} missing from {html}");
        }
    }
}
