use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::components::label::LabelContext;

#[component]
pub fn Select(
    #[prop(optional)] disabled: bool,
    #[prop(optional)] multiple: bool,
    children: Children,
) -> impl IntoView {
    let id = generate_id("select");

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let labelledby = label_ctx.labelledby();

    view! {
        <div
            id=id
            attr:data-disabled=disabled.then_some("")
        >
            <select
                aria-labelledby=move || labelledby.get()
                disabled=disabled
                multiple=multiple
            >
                {children()}
            </select>
        </div>
    }
}
