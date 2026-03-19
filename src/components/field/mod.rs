use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::primitives::focus::get_focusable_elements;
use crate::components::label::LabelContext;
use crate::components::description::DescriptionContext;

#[component]
pub fn Field(
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx);

    let field_ref = NodeRef::<leptos::html::Div>::new();

    field_ref.on_load(move |el| {
        let el: &web_sys::HtmlElement = &el;
        let focusable = get_focusable_elements(el.as_ref());
        if let Some(first) = focusable.first() {
            label_ctx.set_target(first.clone());
        }
    });

    view! {
        <div
            node_ref=field_ref
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
        </div>
    }
}

#[component]
pub fn Fieldset(
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let id = generate_id("fieldset");

    view! {
        <fieldset
            id=id
            disabled=disabled
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
        </fieldset>
    }
}

#[component]
pub fn Legend(
    children: Children,
) -> impl IntoView {
    view! {
        <legend>
            {children()}
        </legend>
    }
}
