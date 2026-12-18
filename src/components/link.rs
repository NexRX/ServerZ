use topcoat::{
    Result,
    context::Cx,
    router::Href,
    view::{AttributeValueViewParts, Attributes, Child, View, class, component, view},
};

#[component]
pub async fn link<T, P, Q, F>(
    cx: &Cx,
    href: Href<T, P, Q, F>,
    #[default]
    #[into]
    class: Option<&str>,
    #[default] mut attrs: Attributes,
    #[default]
    #[into]
    child: Option<Child<'_>>,
) -> Result<impl View>
where
    T: topcoat::router::HrefTarget,
    P: topcoat::router::HrefParams,
    Q: topcoat::router::HrefQueries,
    F: std::fmt::Display,
    Href<T, P, Q, F>: AttributeValueViewParts + Send,
{
    let link_string = href.resolve(cx);
    Ok(view! {
        <a
            href=(href)
            class=(class!("link", class.unwrap_or_default(), attrs.remove("class")))
            (attrs)
        >
            match child {
                Some(child) => (child),
                None => (link_string),
            }
        </a>
    })
}
