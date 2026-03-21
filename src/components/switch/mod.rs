use leptos::prelude::*;
use crate::primitives::controllable::Controllable;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::components::label::LabelContext;
use crate::components::description::DescriptionContext;

#[component]
pub fn Switch(
    #[prop(optional, into)] checked: Option<Signal<bool>>,
    #[prop(optional)] default_checked: bool,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional)] disabled: bool,
    /// When provided, renders a hidden input for native form submission.
    #[prop(optional)] name: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let controllable = Controllable::new(checked, default_checked, on_change);
    let id = generate_id("switch");
    let button_ref = NodeRef::<leptos::html::Button>::new();

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx.clone());

    button_ref.on_load({
        let label_ctx = label_ctx.clone();
        move |el| {
            label_ctx.set_target(el.into());
        }
    });

    let toggle = move || {
        if !disabled {
            controllable.set(!controllable.get());
        }
    };

    let handle_click = move |_ev: web_sys::MouseEvent| {
        toggle();
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if let Some(Key::Space) = Key::from_event(&ev) {
            ev.prevent_default();
            toggle();
        }
        // Enter intentionally unhandled — allows default form submission
    };

    let labelledby = label_ctx.labelledby();
    let describedby = desc_ctx.describedby();

    view! {
        <button
            id=id
            node_ref=button_ref
            role="switch"
            type="button"
            tabindex="0"
            aria-checked=move || controllable.get().to_string()
            aria-labelledby=move || labelledby.get()
            aria-describedby=move || describedby.get()
            disabled=disabled
            on:click=handle_click
            on:keydown=handle_keydown
            class:checked=move || controllable.get()
            attr:data-disabled=disabled.then_some("")
        >
            {children.map(|c| c())}
        </button>
        {name.map(|name| view! {
            <input
                type="hidden"
                name=name
                value=move || if controllable.get() { "on" } else { "" }
            />
        })}
    }
}
