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
    let item_count = RwSignal::new(0usize);

    let ctx = MenuContext {
        state,
        button_id,
        items_id,
        button_ref,
        items_ref,
        active_item_idx,
        item_count,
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
        let is_open = ctx.state.get().is_open();
        match Key::from_event(&ev) {
            Some(Key::Enter | Key::Space) if !is_open => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
                ctx.active_item_idx.set(Some(0));
            }
            Some(Key::Enter | Key::Space) if is_open => {
                ev.prevent_default();
                if let Some(idx) = ctx.active_item_idx.get() {
                    if let Some(container) = ctx.items_ref.get() {
                        let el: &web_sys::Element = &container;
                        if let Ok(items) = el.query_selector_all("[role='menuitem']:not([data-disabled])") {
                            if let Some(item) = items.item(idx as u32) {
                                use wasm_bindgen::JsCast;
                                if let Some(html_el) = item.dyn_ref::<web_sys::HtmlElement>() {
                                    html_el.click();
                                }
                            }
                        }
                    }
                }
                ctx.state.set(OpenClosedState::Closed);
                ctx.active_item_idx.set(None);
            }
            Some(Key::ArrowDown) => {
                ev.prevent_default();
                if !is_open {
                    ctx.state.set(OpenClosedState::Open);
                }
                let count = ctx.item_count.get();
                if count > 0 {
                    ctx.active_item_idx.update(|idx| {
                        *idx = Some(idx.map_or(0, |i| (i + 1) % count));
                    });
                }
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                if !is_open {
                    ctx.state.set(OpenClosedState::Open);
                }
                let count = ctx.item_count.get();
                if count > 0 {
                    ctx.active_item_idx.update(|idx| {
                        *idx = Some(match *idx {
                            Some(i) if i > 0 => i - 1,
                            _ => count - 1,
                        });
                    });
                }
            }
            Some(Key::Home) if is_open => {
                ev.prevent_default();
                ctx.active_item_idx.set(Some(0));
            }
            Some(Key::End) if is_open => {
                ev.prevent_default();
                let count = ctx.item_count.get();
                if count > 0 {
                    ctx.active_item_idx.set(Some(count - 1));
                }
            }
            Some(Key::Escape) if is_open => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Closed);
                ctx.active_item_idx.set(None);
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
                let count = ctx.item_count.get();
                if count > 0 {
                    ctx.active_item_idx.update(|idx| {
                        *idx = Some(idx.map_or(0, |i| (i + 1) % count));
                    });
                }
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                let count = ctx.item_count.get();
                if count > 0 {
                    ctx.active_item_idx.update(|idx| {
                        *idx = Some(match *idx {
                            Some(i) if i > 0 => i - 1,
                            _ => count - 1,
                        });
                    });
                }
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

    move || {
        if ctx.state.get().is_open() {
            ctx.items_ref.on_load(move |el| {
                let _ = el.focus();
            });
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
    let ctx = expect_component_context::<MenuContext>("MenuItem", "Menu");
    let id = generate_id("menu-item");

    let my_index = {
        let idx = ctx.item_count.get_untracked();
        ctx.item_count.update(|c| *c += 1);
        idx
    };

    let is_active = move || ctx.active_item_idx.get() == Some(my_index);

    view! {
        <div
            id=id
            role="menuitem"
            tabindex="-1"
            aria-disabled=disabled.to_string()
            attr:data-disabled=disabled.then_some("")
            class:active=is_active
        >
            {children()}
        </div>
    }
}
