mod context;

use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::context::expect_component_context;
use crate::primitives::open_closed::OpenClosedState;
use context::MenuContext;

#[component]
pub fn Menu(
    children: Children,
) -> impl IntoView {
    let state = RwSignal::new(OpenClosedState::Closed);
    let button_id = StoredValue::new(generate_id("menu-button"));
    let items_id = StoredValue::new(generate_id("menu-items"));
    let button_ref = NodeRef::<leptos::html::Button>::new();
    let items_ref = NodeRef::<leptos::html::Div>::new();
    let active_item_idx = RwSignal::new(Option::<usize>::None);

    let ctx = MenuContext {
        state,
        button_id,
        items_id,
        button_ref,
        items_ref,
        active_item_idx,
    };
    provide_context(ctx);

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
pub fn MenuButton(
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<MenuContext>("MenuButton", "Menu");

    let toggle = move |_: web_sys::MouseEvent| {
        ctx.state.update(|s| *s = s.toggle());
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        match Key::from_event(&ev) {
            Some(Key::Enter | Key::Space | Key::ArrowDown) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
                ctx.active_item_idx.set(Some(0));
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
            }
            _ => {}
        }
    };

    let button_id = ctx.button_id.get_value();
    let items_id = ctx.items_id.get_value();

    view! {
        <button
            id=button_id
            node_ref=ctx.button_ref
            type="button"
            aria-haspopup="menu"
            aria-expanded=move || ctx.state.get().is_open().to_string()
            aria-controls=items_id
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
pub fn MenuItems(
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_component_context::<MenuContext>("MenuItems", "Menu");

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        match Key::from_event(&ev) {
            Some(Key::Escape) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Closed);
                if let Some(btn) = ctx.button_ref.get() {
                    let _ = btn.focus();
                }
            }
            Some(Key::ArrowDown) => {
                ev.prevent_default();
                ctx.active_item_idx.update(|idx| {
                    *idx = Some(idx.map_or(0, |i| i + 1));
                });
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                ctx.active_item_idx.update(|idx| {
                    *idx = idx.and_then(|i| i.checked_sub(1)).or(Some(0));
                });
            }
            Some(Key::Home) => {
                ev.prevent_default();
                ctx.active_item_idx.set(Some(0));
            }
            Some(Key::Enter | Key::Space) => {
                ev.prevent_default();
                // Activate current item - consumer handles via on:click on MenuItem
                ctx.state.set(OpenClosedState::Closed);
                if let Some(btn) = ctx.button_ref.get() {
                    let _ = btn.focus();
                }
            }
            Some(Key::Tab) => {
                ev.prevent_default();
            }
            _ => {}
        }
    };

    let items_id = ctx.items_id.get_value();
    let button_id = ctx.button_id.get_value();

    ctx.items_ref.on_load(move |el| {
        let _ = el.focus();
    });

    move || {
        if ctx.state.get().is_open() {
            Some(view! {
                <div
                    id=items_id.clone()
                    node_ref=ctx.items_ref
                    role="menu"
                    tabindex="0"
                    aria-labelledby=button_id.clone()
                    on:keydown=handle_keydown
                    attr:data-open=""
                    style:outline="none"
                >
                    {children()}
                </div>
            })
        } else {
            None
        }
    }
}

#[component]
pub fn MenuItem(
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let id = generate_id("menu-item");

    view! {
        <div
            id=id
            role="menuitem"
            tabindex="-1"
            aria-disabled=disabled.to_string()
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
        </div>
    }
}
