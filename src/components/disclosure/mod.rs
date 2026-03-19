mod context;

use leptos::prelude::*;
use crate::primitives::controllable::Controllable;
use crate::primitives::id::generate_id;
use crate::primitives::context::expect_component_context;
use crate::primitives::keyboard::Key;
use context::DisclosureContext;

#[component]
pub fn Disclosure(
    #[prop(optional)] default_open: bool,
    #[prop(optional, into)] open: Option<Signal<bool>>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let state = Controllable::new(open, default_open, on_change);

    let button_id = StoredValue::new(generate_id("disclosure-button"));
    let panel_id = StoredValue::new(generate_id("disclosure-panel"));
    let button_ref = NodeRef::<leptos::html::Button>::new();
    let panel_ref = NodeRef::<leptos::html::Div>::new();

    let ctx = DisclosureContext {
        state,
        button_id,
        panel_id,
        button_ref,
        panel_ref,
    };

    provide_context(ctx);

    view! {
        <div
            attr:data-open=move || state.get().then_some("")
            attr:data-closed=move || (!state.get()).then_some("")
        >
            {children()}
        </div>
    }
}

#[component]
pub fn DisclosureButton(
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<DisclosureContext>("DisclosureButton", "Disclosure");

    let toggle = move |_: web_sys::MouseEvent| {
        ctx.state.set(!ctx.state.get());
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if let Some(Key::Enter | Key::Space) = Key::from_event(&ev) {
            ev.prevent_default();
            ctx.state.set(!ctx.state.get());
        }
    };

    let button_id = ctx.button_id.get_value();
    let panel_id = ctx.panel_id.get_value();

    view! {
        <button
            id=button_id
            node_ref=ctx.button_ref
            type="button"
            aria-expanded=move || ctx.state.get().to_string()
            aria-controls=panel_id
            on:click=toggle
            on:keydown=handle_keydown
            attr:data-open=move || ctx.state.get().then_some("")
            attr:data-closed=move || (!ctx.state.get()).then_some("")
        >
            {children()}
        </button>
    }
}

#[component]
pub fn DisclosurePanel(
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_component_context::<DisclosureContext>("DisclosurePanel", "Disclosure");

    let panel_id = ctx.panel_id.get_value();
    let button_id = ctx.button_id.get_value();

    move || {
        if ctx.state.get() {
            Some(view! {
                <div
                    id=panel_id.clone()
                    node_ref=ctx.panel_ref
                    role="region"
                    aria-labelledby=button_id.clone()
                    attr:data-open=""
                >
                    {children()}
                </div>
            })
        } else {
            None
        }
    }
}
