mod context;

use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::open_closed::OpenClosedState;
use context::DisclosureContext;

#[component]
pub fn Disclosure(
    #[prop(optional)] default_open: bool,
    #[prop(optional, into)] open: Option<Signal<bool>>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let initial_state = if default_open {
        OpenClosedState::Open
    } else {
        OpenClosedState::Closed
    };

    let state = RwSignal::new(initial_state);

    if let Some(open_signal) = open {
        Effect::new(move |_| {
            state.set(OpenClosedState::from(open_signal.get()));
        });
    }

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

    if let Some(on_change) = on_change {
        Effect::new(move |_| {
            on_change.run(state.get().is_open());
        });
    }

    view! {
        <div
            attr:data-open=move || state.get().is_open().then_some("")
            attr:data-closed=move || state.get().is_closed().then_some("")
        >
            {children()}
        </div>
    }
}

#[component]
pub fn DisclosureButton(
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<DisclosureContext>();

    let toggle = move |_: web_sys::MouseEvent| {
        ctx.state.update(|s| *s = s.toggle());
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if let Some(Key::Enter | Key::Space) = Key::from_event(&ev) {
            ev.prevent_default();
            ctx.state.update(|s| *s = s.toggle());
        }
    };

    let button_id = ctx.button_id.get_value();
    let panel_id = ctx.panel_id.get_value();

    view! {
        <button
            id=button_id
            node_ref=ctx.button_ref
            type="button"
            aria-expanded=move || ctx.state.get().is_open().to_string()
            aria-controls=panel_id
            on:click=toggle
            on:keydown=handle_keydown
            attr:data-open=move || ctx.state.get().is_open().then_some("")
            attr:data-closed=move || ctx.state.get().is_closed().then_some("")
        >
            {children()}
        </button>
    }
}

#[component]
pub fn DisclosurePanel(
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_context::<DisclosureContext>();

    let panel_id = ctx.panel_id.get_value();
    let button_id = ctx.button_id.get_value();

    move || {
        if ctx.state.get().is_open() {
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
