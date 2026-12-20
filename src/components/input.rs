use derive_more::IsVariant;
use server_z_macros::TailwindClass;
use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, expr, signal},
    view::{AttributeValue, Attributes, Child, View, class, component, view},
};

/// Native input control types supported by the input component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, IsVariant, TailwindClass)]
pub enum InputType {
    #[default]
    #[class = "text"]
    Text,
    #[class = "textarea"]
    TextArea,
    #[class = "password"]
    Password,
    #[class = "checkbox"]
    Toggle,
    #[class = "email"]
    Email,
    #[class = "number"]
    Number,
    #[class = "date"]
    Date,
    #[class = "datetime-local"]
    DatetimeLocal,
    #[class = "week"]
    Week,
    #[class = "month"]
    Month,
    #[class = "tel"]
    Tel,
    #[class = "url"]
    Url,
    #[class = "search"]
    Search,
    #[class = "time"]
    Time,
    Custom(&'static str),
}

/// Input colors matching daisyUI's color system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, TailwindClass)]
pub enum InputColor {
    #[default]
    #[class = "input-neutral"]
    Neutral,
    #[class = "input-primary"]
    Primary,
    #[class = "input-secondary"]
    Secondary,
    #[class = "input-accent"]
    Accent,
    #[class = "input-info"]
    Info,
    #[class = "input-success"]
    Success,
    #[class = "input-warning"]
    Warning,
    #[class = "input-error"]
    Error,
}

impl InputColor {
    fn textarea_class(self) -> &'static str {
        match self {
            Self::Neutral => "textarea-neutral",
            Self::Primary => "textarea-primary",
            Self::Secondary => "textarea-secondary",
            Self::Accent => "textarea-accent",
            Self::Info => "textarea-info",
            Self::Success => "textarea-success",
            Self::Warning => "textarea-warning",
            Self::Error => "textarea-error",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, TailwindClass)]
pub enum InputLabelBasis {
    #[class = "basis-1/4"]
    Quarter,
    #[class = "basis-1/3"]
    Third,
    #[default]
    #[class = "basis-1/2"]
    Half,
}

/// Standard fixed widths for the input control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, TailwindClass)]
pub enum InputControlWidth {
    #[class = "w-12"]
    Xxs,
    #[class = "w-24"]
    Xs,
    #[class = "w-48"]
    Sm,
    #[default]
    #[class = "w-64"]
    Md,
    #[class = "w-80"]
    Lg,
    #[class = "w-96"]
    Xl,
}

/// Input sizes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, TailwindClass)]
pub enum InputSize {
    #[class = "input-xs"]
    Xs,
    #[class = "input-sm"]
    Sm,
    #[default]
    #[class = "input-md"]
    Md,
    #[class = "input-lg"]
    Lg,
    #[class = "input-xl"]
    Xl,
}

impl InputSize {
    fn textarea_class(self) -> &'static str {
        match self {
            Self::Xs => "textarea-xs",
            Self::Sm => "textarea-sm",
            Self::Md => "textarea-md",
            Self::Lg => "textarea-lg",
            Self::Xl => "textarea-xl",
        }
    }
}

/// Input variants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, TailwindClass)]
pub enum InputVariant {
    #[default]
    #[class = ""]
    Default,
    #[class = "input-ghost"]
    Ghost,
}

impl InputVariant {
    fn textarea_class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Ghost => "textarea-ghost",
        }
    }
}

/// Reads a string attribute from `attrs`, if present.
fn attr_str(attrs: &Attributes, key: &str) -> Option<String> {
    match attrs.get(key)? {
        AttributeValue::PromotedStr { value, .. } => Some((**value).to_owned()),
        AttributeValue::StaticStr { value, .. } => Some((**value).to_owned()),
        AttributeValue::String { value, .. } => Some(value.clone()),
        _ => None,
    }
}

fn attr_present(attrs: &Attributes, key: &str) -> bool {
    attrs.get(key).is_some_and(AttributeValue::is_present)
}

/// Mirrors the browser check `/^[^\s@]+@[^\s@]+$/`.
fn looks_like_email(value: &str) -> bool {
    let ok = |part: &str| !part.is_empty() && !part.contains(char::is_whitespace);
    value.split_once('@').is_some_and(|(local, domain)| ok(local) && ok(domain) && !domain.contains('@'))
}

/// Mirrors the browser check `/^[a-z][a-z0-9+.-]*:\/\/\S+$/i`.
fn looks_like_url(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once("://") else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
        && !rest.is_empty()
        && !rest.contains(char::is_whitespace)
}

/// A complete DaisyUI input field.
///
/// This is the single entry point for text inputs and supports:
///
/// - native types through `ty`
/// - all DaisyUI colors, sizes, and the ghost variant
/// - optional `legend`, `label`, and `hint` field content
/// - optional horizontal label layout with `horizontal: true`
/// - optional fixed control widths via `control_width`
/// - DaisyUI validator styling with `validator: true`
/// - a stable fieldset and input wrapper hierarchy with optional custom child content
///
/// # Automatic validation messages
///
/// The component reads the constraints already present on `inner_attrs`
/// (`required`, `minlength`, `maxlength`, `pattern` + `title`, `min`, `max`)
/// and the input type (`email`, `url`) and renders one message per rule.
/// Every rule is a Topcoat runtime expression bound to a signal that tracks
/// the input's value, so all currently failing rules are shown together and
/// update on each keystroke without a server round trip.
#[component]
pub async fn input(
    cx: &Cx,
    #[default] ty: InputType,
    #[default] color: InputColor,
    #[default] size: InputSize,
    #[default]
    #[into]
    control_width: Option<InputControlWidth>,
    #[default] variant: InputVariant,
    #[default(true)] validator: bool,
    #[default(true)] rules_tooltip: bool,
    #[default(false)] horizontal: bool,
    #[default]
    #[into]
    validation_errors: Vec<&str>,

    #[default]
    #[into]
    legend: Option<&str>,
    #[default]
    #[into]
    label: Option<&str>,
    #[default]
    #[into]
    label_for: Option<&str>,
    #[default]
    #[into]
    label_basis: InputLabelBasis,
    #[default]
    #[into]
    hint: Option<&str>,
    #[default]
    #[into]
    prefix: Option<&str>,
    #[default]
    #[into]
    suffix: Option<&str>,
    #[default]
    #[into]
    value: Option<String>,
    #[default] mut attrs: Attributes,
    #[default] mut inner_attrs: Attributes,
) -> Result<impl View> {
    let has_validation_errors = !validation_errors.is_empty();
    let is_textarea = ty == InputType::TextArea;
    let is_toggle = ty == InputType::Toggle;
    let control_width_class = if horizontal && is_textarea {
        "min-w-0 flex-1"
    } else {
        match (control_width, horizontal) {
            (Some(width), _) => width.to_class(),
            (None, true) => "min-w-0 flex-1",
            (None, false) => "w-full",
        }
    };
    let mut control_attrs = Attributes::new();
    if !is_toggle {
        control_attrs.insert(
            cx,
            "data-on:click",
            "if (evt.target === el) el.querySelector('input, textarea')?.focus()",
        );
    }

    // An explicit `ty` wins over a `type` inherited from generated attributes.
    if ty != InputType::Text {
        inner_attrs.remove("type");
    }
    if is_toggle {
        inner_attrs.remove("required");
    }

    let required = attr_present(&inner_attrs, "required");
    let min_length = attr_str(&inner_attrs, "minlength").and_then(|v| v.parse::<usize>().ok());
    let max_length = attr_str(&inner_attrs, "maxlength").and_then(|v| v.parse::<usize>().ok());
    let min = attr_str(&inner_attrs, "min").and_then(|v| v.parse::<f64>().ok());
    let max = attr_str(&inner_attrs, "max").and_then(|v| v.parse::<f64>().ok());
    let pattern = attr_str(&inner_attrs, "pattern");
    let pattern_message =
        attr_str(&inner_attrs, "title").unwrap_or_else(|| "Must match the requested format.".to_owned());
    let is_email = ty == InputType::Email;
    let is_url = ty == InputType::Url;
    let initial_value = value.unwrap_or_else(|| attr_str(&inner_attrs, "value").unwrap_or_default());
    let toggle_checked = match initial_value.as_str() {
        "true" => true,
        "false" => false,
        _ => attr_present(&inner_attrs, "checked"),
    };
    inner_attrs.remove("value");
    if is_toggle {
        inner_attrs.remove("checked");
    }
    let has_rules = required
        || min_length.is_some()
        || max_length.is_some()
        || min.is_some()
        || max.is_some()
        || pattern.is_some()
        || is_email
        || is_url;

    let signal_initial = initial_value.clone();
    let value = signal(cx, move || signal_initial.clone());
    // Length in UTF-8 bytes, using the runtime's built-in `len` on both sides.
    let count = expr!(value.get().len());
    // `raw!` must return runtime values via `cx.hydrate(..)`, and `${v}` is a
    // runtime String object, so it is converted with `String(..)` first.
    let number = expr!({
        let v = value.get();
        raw!(
            "cx.hydrate(String(${v}).trim() === '' ? NaN : Number(String(${v})))",
            v.trim().parse::<f64>().unwrap_or(f64::NAN)
        )
    });
    let email_ok = expr!({
        let v = value.get();
        raw!("cx.hydrate(/^[^\\s@]+@[^\\s@]+$/.test(String(${v})))", looks_like_email(&v))
    });
    let url_ok = expr!({
        let v = value.get();
        raw!("cx.hydrate(/^[a-z][a-z0-9+.-]*:\\/\\/\\S+$/i.test(String(${v})))", looks_like_url(&v))
    });
    // The pattern is only evaluated in the browser; the server render treats it as satisfied.
    let pattern_ok = {
        let pattern = pattern.clone().unwrap_or_default();
        expr!({
            let v = value.get();
            let p = pattern.clone();
            raw!(
                "cx.hydrate(String(${v}) === '' || String(${p}) === '' || new RegExp('^(?:' + String(${p}) + ')$', 'v').test(String(${v})))",
                {
                    let _ = (&v, &p);
                    true
                }
            )
        })
    };
    let mut rule_descriptions: Vec<String> = Vec::new();
    if required {
        rule_descriptions.push("Required".to_owned());
    }
    if is_email {
        rule_descriptions.push("Must be a valid email address".to_owned());
    }
    if is_url {
        rule_descriptions.push("Must be a valid URL".to_owned());
    }
    if let Some(n) = min_length {
        rule_descriptions.push(format!("At least {n} characters"));
    }
    if let Some(n) = max_length {
        rule_descriptions.push(format!("At most {n} characters"));
    }
    if let Some(n) = min {
        rule_descriptions.push(format!("Minimum value {n}"));
    }
    if let Some(n) = max {
        rule_descriptions.push(format!("Maximum value {n}"));
    }
    if pattern.is_some() {
        rule_descriptions.push(pattern_message.clone());
    }

    let min_bound = min;
    let max_bound = max;
    let min = min.unwrap_or(f64::NEG_INFINITY);
    let max = max.unwrap_or(f64::INFINITY);
    let min_len = min_length.unwrap_or(0);
    let max_len = max_length.unwrap_or(usize::MAX);

    let has_rule_descriptions = !rule_descriptions.is_empty();
    let textarea_rule_descriptions = rule_descriptions.clone();
    let input_rule_descriptions = rule_descriptions;
    let textarea_initial_value = initial_value.clone();
    let input_initial_value = initial_value;
    let oninput = expr!(|e: Event| value.set(e.target.value));
    let password_visible = (ty == InputType::Password).then(|| signal(cx, || false));

    Ok(view! {
        <fieldset class=(class!("fieldset", attrs.remove("class"))) (attrs)>
            if let Some(legend) = legend {
                <legend class="fieldset-legend">(legend)</legend>
            }
            <div
                class=(class!(
                    "flex",
                    "w-full",
                    "gap-2",
                    if horizontal { "flex-row items-center" } else { "flex-col" },
                ))
            >
                if let Some(label) = label {
                    <label
                        class=(class!(
                            "label",
                            "whitespace-pre-line",
                            "min-w-0" if horizontal,
                            label_basis.to_class() if horizontal,
                        ))
                        for=(label_for)
                    >
                        (label)
                    </label>
                }
                <div
                    class=(class!(
                        "input" if !is_textarea && !is_toggle,
                        "flex flex-col" if is_textarea,
                        "max-w-full" if !is_toggle,
                        if horizontal { "min-w-0 ml-auto" } else { "" },
                        control_width_class if !is_toggle,
                        color.to_class() if !is_textarea && !is_toggle,
                        size.to_class() if !is_textarea && !is_toggle,
                        variant.to_class() if !is_textarea && !is_toggle,
                        if !is_textarea
                            && !is_toggle
                            && (validator || has_validation_errors) {
                            "validator"
                        } else {
                            ""
                        },
                        if !is_textarea && !is_toggle && has_validation_errors {
                            "input-error"
                        } else {
                            ""
                        },
                    ))
                    (control_attrs)
                >
                    if let Some(prefix) = prefix {
                        (prefix)
                    }

                    match ty {
                        InputType::TextArea => <div class="relative w-full">
                            <textarea
                                class=(class!(
                                    "grow",
                                    "w-full",
                                    ty.to_class(),
                                    color.textarea_class(),
                                    size.textarea_class(),
                                    variant.textarea_class(),
                                    "validator" if validator || has_validation_errors,
                                    "textarea-error" if has_validation_errors,
                                    inner_attrs.remove("class"),
                                ))
                                (inner_attrs)
                                @input=(oninput)
                            >
                                (textarea_initial_value)
                            </textarea>
                            if rules_tooltip && has_rule_descriptions {
                                <span
                                    class=(class!(
                                        "tooltip tooltip-left cursor-help opacity-60 absolute top-3 right-3 z-10",
                                        "tooltip-error" if has_validation_errors,
                                    ))
                                    tabindex="0"
                                    aria-label="Validation rules"
                                >
                                    <div class="tooltip-content text-left">
                                        <ul class="list-disc list-inside whitespace-nowrap">
                                            for rule in textarea_rule_descriptions {
                                                <li>(rule)</li>
                                            }
                                        </ul>
                                    </div>
                                    <div
                                        class="iconify solar--info-circle-outline h-4 text-[1rem] text-base-content"
                                    ></div>
                                </span>
                            }
                        </div>,
                        InputType::Password => {
                            let password_visible = password_visible
                                .clone()
                                .expect("password signal");
                            <input
                                :type=$(if password_visible.get() {
                                    "text"
                                } else {
                                    "password"
                                })
                                value=(input_initial_value)
                                class=(class!(
                                    "grow [&::-webkit-inner-spin-button]:appearance-auto [&::-webkit-inner-spin-button]:opacity-100 [&::-webkit-outer-spin-button]:appearance-auto [&::-webkit-outer-spin-button]:opacity-100",
                                    ty.to_class(),
                                    inner_attrs.remove("class"),
                                ))
                                (inner_attrs)
                                @input=(oninput)
                            />
                        }
                        InputType::Toggle => <input
                            type=(ty.to_class())
                            checked=(toggle_checked)
                            value=(input_initial_value)
                            class=(class!(
                                "toggle checked:bg-primary checked:border-base-300",
                                inner_attrs.remove("class"),
                            ))
                            (inner_attrs)
                            @input=(oninput)
                        />,
                        _ => <input
                            type=(ty.to_class())
                            value=(input_initial_value)
                            class=(class!(
                                "grow [&::-webkit-inner-spin-button]:appearance-auto [&::-webkit-inner-spin-button]:opacity-100 [&::-webkit-outer-spin-button]:appearance-auto [&::-webkit-outer-spin-button]:opacity-100",
                                ty.to_class(),
                                inner_attrs.remove("class"),
                            ))
                            (inner_attrs)
                            @input=(oninput)
                        />,
                    }
                    if let Some(suffix) = suffix {
                        (suffix)
                    }
                    if let Some(password_visible) = password_visible {
                        <button
                            type="button"
                            class="tooltip tooltip-left inline-flex h-4 w-4 cursor-pointer items-center justify-center opacity-60 hover:opacity-100 focus-visible:outline-2 focus-visible:outline-offset-2"
                            :aria-label=$(if password_visible.get() {
                                "Hide password"
                            } else {
                                "Show password"
                            })
                            :aria-pressed=$(password_visible.get())
                            @click=$(|_e: Event| password_visible.set(
                                    !password_visible.get(),
                                ))
                        >
                            <div class="tooltip-content">
                                $(if password_visible.get() {
                                    "Hide password"
                                } else {
                                    "Show password"
                                })
                            </div>
                            <div class="iconify solar--eye-bold-duotone text-[1rem]"></div>
                        </button>
                    }
                    if rules_tooltip
                        && has_rule_descriptions
                        && !is_textarea
                        && ty != InputType::Toggle {
                        <span
                            class="tooltip tooltip-left cursor-help opacity-60 h-4 max-h-4"
                            tabindex="0"
                            aria-label="Validation rules"
                        >
                            <div class="tooltip-content text-left">
                                <ul class="list-disc list-inside whitespace-nowrap">
                                    for rule in input_rule_descriptions {
                                        <li>(rule)</li>
                                    }
                                </ul>
                            </div>
                            <div
                                class="iconify solar--info-circle-outline text-[1rem] text-base-content my-auto"
                            ></div>
                        </span>
                    }
                </div>
            </div>
            if validator || has_validation_errors || hint.is_some() {
                <div class="validator-hint whitespace-normal">
                    for message in validation_errors {
                        <p>(message)</p>
                    }
                    if has_rules {
                        if required {
                            <p :hidden=$(!value.get().is_empty())>
                                "This field is required."
                            </p>
                        }
                        if is_email {
                            <p :hidden=$(if count > 0 { email_ok } else { true })>
                                "Enter a valid email address."
                            </p>
                        }
                        if is_url {
                            <p :hidden=$(if count > 0 { url_ok } else { true })>
                                "Enter a valid URL."
                            </p>
                        }
                        if let Some(n) = min_length {
                            <p
                                :hidden=$(if count > 0 { count >= min_len } else { true })
                            >
                                "Must be at least "
                                (n)
                                " characters."
                            </p>
                        }
                        if let Some(n) = max_length {
                            <p :hidden=$(count <= max_len)>
                                "Must be at most "
                                (n)
                                " characters."
                            </p>
                        }
                        if pattern.is_some() {
                            <p :hidden=$(pattern_ok)>(pattern_message)</p>
                        }
                        if let Some(n) = min_bound {
                            <p :hidden=$(!(number < min))>
                                "Must be at least "
                                (n)
                                "."
                            </p>
                        }
                        if let Some(n) = max_bound {
                            <p :hidden=$(!(number > max))>
                                "Must be at most "
                                (n)
                                "."
                            </p>
                        }
                    }
                    if let Some(hint) = hint {
                        <p class="opacity-70">(hint)</p>
                    }
                </div>
            }
        </fieldset>
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use topcoat::view::ViewExt;

    fn attrs(pairs: &[(&str, &str)]) -> Attributes {
        let cx = &Cx::new();
        let mut attrs = Attributes::new();
        for (key, value) in pairs {
            attrs.insert(cx, (*key).to_owned(), (*value).to_owned());
        }
        attrs
    }

    async fn render_without_tooltip(inner: Attributes) -> String {
        let cx = &Cx::new();
        view! { input(inner_attrs: inner, rules_tooltip: false) }.single().await.unwrap().render(cx)
    }

    async fn render(ty: InputType, inner: Attributes, errors: Vec<&str>) -> String {
        let cx = &Cx::new();
        view! { input(ty: ty, inner_attrs: inner, validation_errors: errors) }.single().await.unwrap().render(cx)
    }

    async fn render_with_label(horizontal: bool) -> String {
        let cx = &Cx::new();
        view! { input(label: "Name", horizontal: horizontal, rules_tooltip: false) }.single().await.unwrap().render(cx)
    }

    /// Returns the opening `<p ...>` tag that precedes `message`.
    fn tag_for<'a>(html: &'a str, message: &str) -> &'a str {
        let end = html.find(message).unwrap_or_else(|| panic!("`{message}` not rendered in {html}"));
        let start = html[..end].rfind("<p").unwrap();
        &html[start..end]
    }

    fn is_hidden(html: &str, message: &str) -> bool {
        tag_for(html, message).contains(" hidden")
    }

    #[test]
    fn input_type_tailwind_class_supports_custom_values() {
        assert_eq!(InputType::Text.to_class(), "text");
        assert_eq!(InputType::Custom("color").to_class(), "color");
    }

    #[test]
    fn toggle_input_type_uses_checkbox() {
        assert_eq!(InputType::Toggle.to_class(), "checkbox");
    }

    #[tokio::test]
    async fn clicking_input_wrapper_focuses_the_control() {
        let html = render_without_tooltip(Attributes::new()).await;

        assert!(
            html.contains("data-on:click=\"if (evt.target === el) el.querySelector('input, textarea')?.focus()\""),
            "{html}"
        );
    }

    #[tokio::test]
    async fn toggle_renders_checkbox_with_daisyui_class() {
        let html = render(InputType::Toggle, Attributes::new(), vec![]).await;
        assert!(html.contains("type=\"checkbox\""), "{html}");
        assert!(html.contains("class=\"toggle"), "{html}");
    }

    #[tokio::test]
    async fn toggle_does_not_inherit_required_for_boolean_fields() {
        let html = render(InputType::Toggle, attrs(&[("required", "")]), vec![]).await;
        let start = html.find("<input").expect("input element");
        let end = start + html[start..].find("/>").expect("input end") + 1;
        let input = &html[start..=end];

        assert!(!input.contains(" required"), "{input}");
        assert!(!html.contains("This field is required."), "{html}");
    }

    #[tokio::test]
    async fn toggle_checked_state_comes_from_boolean_value() {
        let checked_html = render(InputType::Toggle, attrs(&[("value", "true")]), vec![]).await;
        let start = checked_html.find("<input").expect("input element");
        let end = start + checked_html[start..].find("/>").expect("input end") + 1;
        assert!(checked_html[start..=end].contains(" checked="), "{checked_html}");

        let unchecked_html = render(InputType::Toggle, attrs(&[("value", "false")]), vec![]).await;
        let start = unchecked_html.find("<input").expect("input element");
        let end = start + unchecked_html[start..].find("/>").expect("input end") + 1;
        assert!(!unchecked_html[start..=end].contains(" checked="), "{unchecked_html}");
    }

    #[test]
    fn email_helper() {
        assert!(looks_like_email("a@b.co"));
        assert!(!looks_like_email("ab.co"));
        assert!(!looks_like_email("@b"));
        assert!(!looks_like_email("a@"));
        assert!(!looks_like_email("a@@b"));
        assert!(!looks_like_email("a b@c"));
    }

    #[test]
    fn url_helper() {
        assert!(looks_like_url("https://example.com"));
        assert!(looks_like_url("ftp+x://host"));
        assert!(!looks_like_url("example.com"));
        assert!(!looks_like_url("://x"));
        assert!(!looks_like_url("1http://x"));
        assert!(!looks_like_url("http://"));
        assert!(!looks_like_url("http://a b"));
    }

    #[test]
    fn attribute_helpers() {
        let a = attrs(&[("minlength", "3")]);
        assert_eq!(attr_str(&a, "minlength").as_deref(), Some("3"));
        assert_eq!(attr_str(&a, "missing"), None);
        assert!(attr_present(&a, "minlength"));
        assert!(!attr_present(&a, "missing"));
    }

    #[tokio::test]
    async fn horizontal_layout_places_control_beside_label() {
        let vertical = render_with_label(false).await;
        assert!(vertical.contains("flex-col"), "{vertical}");
        assert!(vertical.contains("w-full"), "{vertical}");

        let horizontal = render_with_label(true).await;
        assert!(horizontal.contains("flex-row items-center"), "{horizontal}");
        assert!(horizontal.contains("min-w-0 flex-1"), "{horizontal}");
    }

    #[tokio::test]
    async fn label_rustdoc_newlines_are_preserved_for_display() {
        let description = "First line.\nSecond line.";
        let cx = &Cx::new();
        let html = view! {
            input(label: description, horizontal: true, rules_tooltip: false)
        }
        .single()
        .await
        .unwrap()
        .render(cx);

        assert!(html.contains("whitespace-pre-line"), "{html}");
        assert!(html.contains("basis-1/2"), "{html}");
        assert!(html.contains("min-w-0"), "{html}");
        assert!(html.contains(description), "{html}");
    }

    #[tokio::test]
    async fn control_width_selects_standard_widths() {
        let widths = [
            (InputControlWidth::Sm, "w-48"),
            (InputControlWidth::Md, "w-64"),
            (InputControlWidth::Lg, "w-80"),
            (InputControlWidth::Xl, "w-96"),
        ];

        for (width, class) in widths {
            let cx = &Cx::new();
            let html = view! { input(control_width: width, rules_tooltip: false) }.single().await.unwrap().render(cx);
            assert!(html.contains(class), "expected {class} in {html}");
        }
    }

    #[tokio::test]
    async fn no_rules_renders_no_messages() {
        let html = render(InputType::Text, Attributes::new(), vec![]).await;
        assert!(!html.contains("This field is required."));
        assert!(!html.contains("data-topcoat-bind:hidden"));
    }

    #[tokio::test]
    async fn required_rule() {
        let msg = "This field is required.";
        let empty = render(InputType::Text, attrs(&[("required", "")]), vec![]).await;
        assert!(!is_hidden(&empty, msg));
        assert!(empty.contains("data-topcoat-bind:hidden"));

        let filled = render(InputType::Text, attrs(&[("required", ""), ("value", "x")]), vec![]).await;
        assert!(is_hidden(&filled, msg));
    }

    #[tokio::test]
    async fn minlength_rule() {
        let msg = "Must be at least 3 characters.";
        let short = attrs(&[("minlength", "3"), ("value", "ab")]);
        assert!(!is_hidden(&render(InputType::Text, short, vec![]).await, msg));
        let ok = attrs(&[("minlength", "3"), ("value", "abc")]);
        assert!(is_hidden(&render(InputType::Text, ok, vec![]).await, msg));
        let empty = attrs(&[("minlength", "3")]);
        assert!(is_hidden(&render(InputType::Text, empty, vec![]).await, msg));
    }

    #[tokio::test]
    async fn maxlength_rule() {
        let msg = "Must be at most 3 characters.";
        let long = attrs(&[("maxlength", "3"), ("value", "abcd")]);
        assert!(!is_hidden(&render(InputType::Text, long, vec![]).await, msg));
        let ok = attrs(&[("maxlength", "3"), ("value", "abc")]);
        assert!(is_hidden(&render(InputType::Text, ok, vec![]).await, msg));
    }

    #[tokio::test]
    async fn length_is_measured_in_utf8_bytes() {
        let msg = "Must be at most 2 characters.";
        let a = attrs(&[("maxlength", "2"), ("value", "éé")]);
        assert!(!is_hidden(&render(InputType::Text, a, vec![]).await, msg));
    }

    #[tokio::test]
    async fn min_and_max_rules() {
        let min_msg = "Must be at least 1.";
        let max_msg = "Must be at most 10.";
        let low = attrs(&[("min", "1"), ("max", "10"), ("value", "0")]);
        let html = render(InputType::Number, low, vec![]).await;
        assert!(!is_hidden(&html, min_msg));
        assert!(is_hidden(&html, max_msg));

        let high = attrs(&[("min", "1"), ("max", "10"), ("value", "11")]);
        let html = render(InputType::Number, high, vec![]).await;
        assert!(is_hidden(&html, min_msg));
        assert!(!is_hidden(&html, max_msg));

        let ok = attrs(&[("min", "1"), ("max", "10"), ("value", "5")]);
        let html = render(InputType::Number, ok, vec![]).await;
        assert!(is_hidden(&html, min_msg));
        assert!(is_hidden(&html, max_msg));

        let empty = attrs(&[("min", "1"), ("max", "10")]);
        let html = render(InputType::Number, empty, vec![]).await;
        assert!(is_hidden(&html, min_msg));
        assert!(is_hidden(&html, max_msg));
    }

    #[tokio::test]
    async fn email_rule() {
        let msg = "Enter a valid email address.";
        let bad = attrs(&[("value", "nope")]);
        assert!(!is_hidden(&render(InputType::Email, bad, vec![]).await, msg));
        let ok = attrs(&[("value", "a@b.co")]);
        assert!(is_hidden(&render(InputType::Email, ok, vec![]).await, msg));
        let empty = Attributes::new();
        assert!(is_hidden(&render(InputType::Email, empty, vec![]).await, msg));
    }

    #[tokio::test]
    async fn url_rule() {
        let msg = "Enter a valid URL.";
        let bad = attrs(&[("value", "example.com")]);
        assert!(!is_hidden(&render(InputType::Url, bad, vec![]).await, msg));
        let ok = attrs(&[("value", "https://example.com")]);
        assert!(is_hidden(&render(InputType::Url, ok, vec![]).await, msg));
    }

    #[tokio::test]
    async fn pattern_rule_uses_title_and_is_browser_bound() {
        let a = attrs(&[("pattern", "[a-z]+"), ("title", "Letters only")]);
        let html = render(InputType::Text, a, vec![]).await;
        assert!(html.contains("Letters only"));
        assert!(html.contains("data-topcoat-bind:hidden"));
        assert!(html.contains("new RegExp"));

        let default = attrs(&[("pattern", "[a-z]+")]);
        let html = render(InputType::Text, default, vec![]).await;
        assert!(html.contains("Must match the requested format."));
    }

    #[tokio::test]
    async fn multiple_rules_can_fail_together() {
        let a = attrs(&[("required", ""), ("minlength", "5"), ("pattern", "[0-9]+"), ("value", "ab")]);
        let html = render(InputType::Text, a, vec![]).await;
        assert!(is_hidden(&html, "This field is required."));
        assert!(!is_hidden(&html, "Must be at least 5 characters."));
    }

    #[tokio::test]
    async fn server_errors_render_without_rules() {
        let html = render(InputType::Text, Attributes::new(), vec!["Username taken"]).await;
        assert!(html.contains("Username taken"));
        assert!(html.contains("input-error"));
        assert!(html.contains("validator"));
    }

    #[tokio::test]
    async fn password_input_renders_visibility_toggle() {
        let html = render(InputType::Password, Attributes::new(), vec![]).await;

        assert!(html.contains("solar--eye-bold-duotone"), "{html}");
        assert!(html.contains("class=\"input"), "{html}");
        assert!(!html.contains("<label class=\"input"), "{html}");
        assert!(html.contains("tooltip-content"), "{html}");
        assert!(html.contains("data-topcoat-on:click"), "{html}");
        assert!(html.contains("data-topcoat-bind:type"), "{html}");
        assert!(html.contains("Show password"), "{html}");
        assert!(!html.contains("::topcoat::dep"), "{html}");

        let html = render(InputType::Text, Attributes::new(), vec![]).await;
        assert!(!html.contains("solar--eye-bold-duotone"), "{html}");
        assert!(!html.contains("data-topcoat-bind:type"), "{html}");
    }

    /// Every `raw!` snippet must return a runtime value, not a JS primitive,
    /// or the browser binding throws and the message never updates.
    #[tokio::test]
    async fn raw_javascript_returns_runtime_values() {
        let html = render(InputType::Email, attrs(&[("min", "1")]), vec![]).await;
        assert!(html.contains("cx.hydrate(/"), "{html}");
        let html = render(InputType::Number, attrs(&[("min", "1")]), vec![]).await;
        assert!(html.contains("cx.hydrate(String("), "{html}");
        let html = render(InputType::Text, attrs(&[("pattern", "a")]), vec![]).await;
        assert!(html.contains("cx.hydrate(String("), "{html}");
        assert!(!html.contains("[..."), "{html}");
    }

    #[tokio::test]
    async fn tooltip_lists_all_rules() {
        let a = attrs(&[
            ("required", ""),
            ("minlength", "3"),
            ("maxlength", "30"),
            ("pattern", "[a-z]+"),
            ("title", "Letters only"),
        ]);
        let html = render(InputType::Text, a, vec![]).await;
        let tip = &html[html.find("tooltip-content").expect("tooltip")..];
        for rule in ["Required", "At least 3 characters", "At most 30 characters", "Letters only"] {
            assert!(tip.contains(rule), "{rule} missing in {html}");
        }
    }

    #[tokio::test]
    async fn tooltip_includes_type_and_range_rules() {
        let html = render(InputType::Email, attrs(&[("min", "1")]), vec![]).await;
        assert!(html.contains("Must be a valid email address"), "{html}");
        assert!(html.contains("Minimum value 1"), "{html}");
        let html = render(InputType::Url, Attributes::new(), vec![]).await;
        assert!(html.contains("Must be a valid URL"), "{html}");
    }

    #[tokio::test]
    async fn tooltip_can_be_disabled() {
        let html = render_without_tooltip(attrs(&[("required", "")])).await;
        assert!(!html.contains("tooltip"), "{html}");
        assert!(html.contains("This field is required."), "{html}");
    }

    #[tokio::test]
    async fn no_tooltip_without_rules() {
        let html = render(InputType::Text, Attributes::new(), vec![]).await;
        assert!(!html.contains("tooltip"), "{html}");
    }

    #[tokio::test]
    async fn input_wires_value_tracking() {
        let html = render(InputType::Text, attrs(&[("required", "")]), vec![]).await;
        assert!(html.contains("data-topcoat-on:input"));
    }

    #[tokio::test]
    async fn input_initial_value_is_rendered_as_an_attribute() {
        let cx = &Cx::new();
        let html =
            view! { input(ty: InputType::Text, value: "Server name".to_owned()) }.single().await.unwrap().render(cx);

        assert!(html.contains("value=\"Server name\""), "{html}");
    }

    #[tokio::test]
    async fn textarea_type_renders_textarea_and_tracks_value() {
        let html = render(InputType::TextArea, attrs(&[("value", "Description")]), vec![]).await;
        assert!(html.contains("<textarea"), "{html}");
        assert!(html.contains("textarea textarea-neutral textarea-md"), "{html}");
        assert!(!html.contains("class=\"input"), "{html}");
        assert!(html.contains(">Description</textarea>"), "{html}");
        assert!(!html.contains("value=\"Description\""), "{html}");
        assert!(html.contains("data-topcoat-on:input"), "{html}");
        assert!(!html.contains("<input"), "{html}");
    }

    #[tokio::test]
    async fn textarea_tooltip_is_rendered_outside_the_textarea_content() {
        let html = render(InputType::TextArea, attrs(&[("required", "")]), vec![]).await;
        let textarea_start = html.find("<textarea").unwrap();
        let textarea_end = html.find("</textarea>").unwrap();
        let textarea = &html[textarea_start..textarea_end];

        assert!(!textarea.contains("tooltip"), "{textarea}");
        assert!(html.contains("tooltip-left"), "{html}");
        assert!(html.contains("absolute top-3 right-3"), "{html}");
        assert!(html.contains("Required"), "{html}");
    }

    #[tokio::test]
    async fn horizontal_textarea_fills_available_width() {
        let cx = &Cx::new();
        let html = view! {
            input(
                ty: InputType::TextArea,
                horizontal: true,
                control_width: InputControlWidth::Xl,
                rules_tooltip: false
            )
        }
        .single()
        .await
        .unwrap()
        .render(cx);

        assert!(html.contains("min-w-0 flex-1"), "{html}");
        assert!(html.contains("w-full textarea"), "{html}");
        assert!(!html.contains("w-96"), "{html}");
    }
}
