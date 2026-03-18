use leptos::prelude::*;
use crate::primitives::id::generate_id;

#[component]
pub fn Button(
    #[prop(optional)] id: Option<String>,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] r#type: Option<String>,
    children: Children,
) -> impl IntoView {
    let id = id.unwrap_or_else(|| generate_id("button"));
    let button_type = r#type.unwrap_or_else(|| "button".to_string());

    view! {
        <button
            id=id
            type=button_type
            disabled=disabled
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
        </button>
    }
}
