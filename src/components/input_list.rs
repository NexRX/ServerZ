use serde::{Deserialize, Deserializer, de::Error as _};
use topcoat::{
    Result,
    context::Cx,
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
    let payload = serde_json::to_string(&value).expect("a list of strings always serializes to JSON");
    let error_id = element_id(cx);
    let is_empty = value.is_empty();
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
            class="block"
            data-min-items=(min_items.to_string())
            data-max-items=(max_items.map(|max| max.to_string()))
            data-unique=(unique.then_some("true"))
        >
            <fieldset class=(fieldset_class) (attrs)>
                if let Some(legend) = legend {
                    <legend class="fieldset-legend">(legend)</legend>
                }
                if let Some(hint) = hint {
                    <p class="text-base-content/70 whitespace-pre-line">(hint)</p>
                }
                <input type="hidden" name=(name) value=(payload) data-list-value="">
                <ol class="list-decimal space-y-1 pl-6" data-list-items="">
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
                <p class="text-base-content/70" data-list-empty="" hidden=(!is_empty)>
                    "No items yet."
                </p>
                <template data-list-row-template="">input_list_row()</template>
                <label class="flex flex-col gap-1">
                    <span class="label" data-list-label="">"New item"</span>
                    if ty == InputType::TextArea {
                        <textarea
                            class=(control_class)
                            aria-describedby=(&error_id)
                            (inner_attrs)
                            data-list-draft=""
                            disabled=(true)
                        ></textarea>
                    } else {
                        <input
                            type=(ty.to_class())
                            class=(control_class)
                            aria-describedby=(&error_id)
                            (inner_attrs)
                            data-list-draft=""
                            disabled=(true)
                        >
                    }
                </label>
                <div class="flex flex-wrap gap-2">
                    <button
                        type="button"
                        class="btn btn-sm btn-primary"
                        data-list-action="save"
                        disabled=(true)
                    >
                        "Add"
                    </button>
                    <button
                        type="button"
                        class="btn btn-sm btn-ghost"
                        data-list-action="cancel"
                        hidden=(true)
                    >
                        "Cancel"
                    </button>
                </div>
                <p
                    id=(&error_id)
                    class="text-error whitespace-normal"
                    aria-live="polite"
                    data-list-error=""
                ></p>
            </fieldset>
        </serverz-input-list>
    })
}

#[component]
async fn input_list_row(cx: &Cx, #[default] text: &str) -> Result<impl View> {
    Ok(view! {
        <li class="rounded-box bg-base-200 p-2">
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
                        data-list-action="edit"
                        disabled=(true)
                    >
                        "Edit"
                    </button>
                    <button
                        type="button"
                        class="btn btn-xs btn-ghost text-error cursor-pointer"
                        data-list-action="delete"
                        disabled=(true)
                    >
                        "Delete"
                    </button>
                    <button
                        type="button"
                        class="iconify solar--arrow-down-outline text-lg cursor-pointer hover:solar--arrow-down-bold-duotone"
                        data-list-action="down"
                        aria-label="Move item down"
                        disabled=(true)
                    >
                        "Down"
                    </button>
                    <button
                        type="button"
                        class="iconify solar--arrow-up-outline text-lg cursor-pointer hover:solar--arrow-up-bold-duotone"
                        data-list-action="up"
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
            "data-min-items=\"1\"",
            "data-max-items=\"3\"",
            "data-unique=\"true\"",
            "value=\"[]\"",
        ] {
            assert!(html.contains(attr), "{attr} missing from {html}");
        }
    }
}
