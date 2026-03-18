use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::components::label::LabelContext;
use crate::components::description::DescriptionContext;

#[component]
pub fn Field(
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let label_ctx = LabelContext::new();
    provide_context(label_ctx);
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx);

    view! {
        <div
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
