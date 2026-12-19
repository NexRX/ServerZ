use server_z_macros::TailwindClass;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Checkbox colors matching daisyUI's color system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, TailwindClass)]
pub enum CheckboxColor {
    #[default]
    #[class = "checkbox-neutral"]
    Neutral,
    #[class = "checkbox-primary"]
    Primary,
    #[class = "checkbox-secondary"]
    Secondary,
    #[class = "checkbox-accent"]
    Accent,
    #[class = "checkbox-info"]
    Info,
    #[class = "checkbox-success"]
    Success,
    #[class = "checkbox-warning"]
    Warning,
    #[class = "checkbox-error"]
    Error,
}

/// Checkbox sizes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, TailwindClass)]
pub enum CheckboxSize {
    #[class = "checkbox-xs"]
    Xs,
    #[class = "checkbox-sm"]
    Sm,
    #[default]
    #[class = "checkbox-md"]
    Md,
    #[class = "checkbox-lg"]
    Lg,
    #[class = "checkbox-xl"]
    Xl,
}

#[component]
pub async fn checkbox(
    cx: &Cx,
    #[default] color: CheckboxColor,
    #[default] size: CheckboxSize,
    #[default]
    #[into]
    label: Option<&str>,
    #[default(false)] value: bool,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    let hidden_name = attrs.get("name").cloned();
    attrs.remove("required");
    attrs.remove("value");

    Ok(view! {
        <label class="label">
            if let Some(name) = hidden_name {
                <input type="hidden" name=(name) value="false" disabled=(value)>
            }
            <input
                type="checkbox"
                checked=(value)
                value="true"
                data-on:change="el.previousElementSibling && (el.previousElementSibling.disabled = el.checked)"
                class=(class!(
                    "checkbox",
                    color.to_class(),
                    size.to_class(),
                    attrs.remove("class"),
                ))
                (attrs)
            >
            (label.unwrap_or_default())
        </label>
    })
}
