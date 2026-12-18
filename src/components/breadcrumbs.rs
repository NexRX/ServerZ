use topcoat::{
    Result,
    context::Cx,
    router::Href,
    view::{AttributeValueViewParts, Attributes, Child, View, class, component, view},
};

#[component]
pub async fn breadcrumbs(cx: &Cx, #[default] mut attrs: Attributes, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <nav
            aria-label="Breadcrumb"
            class=(class!("breadcrumbs", attrs.remove("class")))
            (attrs)
        >
            <ul>(child)</ul>
        </nav>
    })
}

#[component]
pub async fn breadcrumb_item<T, P, Q, F>(
    cx: &Cx,
    href: Href<T, P, Q, F>,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View>
where
    Href<T, P, Q, F>: AttributeValueViewParts + Send,
{
    Ok(view! {
        <li class=(class!(attrs.remove("class"))) (attrs)>
            <a href=(href)>(child)</a>
        </li>
    })
}
