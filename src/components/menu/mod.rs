mod context;

use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::context::expect_component_context;
use crate::primitives::open_closed::OpenClosedState;
use crate::primitives::timing::request_animation_frame;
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

    let item_callbacks = StoredValue::new(Vec::<Option<Callback<()>>>::new());

    let ctx = MenuContext {
        state,
        button_id,
        items_id,
        button_ref,
        items_ref,
        active_item_idx,
        item_count,
        item_callbacks,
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
        if is_open {
            return;
        }
        match Key::from_event(&ev) {
            Some(Key::Enter | Key::Space | Key::ArrowDown) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
                ctx.active_item_idx.set(Some(0));
                let items_ref = ctx.items_ref;
                request_animation_frame(move || {
                    if let Some(el) = items_ref.get() {
                        let _ = el.focus();
                    }
                });
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
                let count = ctx.item_count.get();
                if count > 0 {
                    ctx.active_item_idx.set(Some(count - 1));
                }
                let items_ref = ctx.items_ref;
                request_animation_frame(move || {
                    if let Some(el) = items_ref.get() {
                        let _ = el.focus();
                    }
                });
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

    let items_id = ctx.items_id.get_value();
    let button_id = ctx.button_id.get_value();

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        let count = ctx.item_count.get();
        match Key::from_event(&ev) {
            Some(Key::ArrowDown) => {
                ev.prevent_default();
                if count > 0 {
                    ctx.active_item_idx.update(|idx| {
                        *idx = Some(idx.map_or(0, |i| (i + 1) % count));
                    });
                }
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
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
            Some(Key::End) => {
                ev.prevent_default();
                if count > 0 {
                    ctx.active_item_idx.set(Some(count - 1));
                }
            }
            Some(Key::Enter | Key::Space) => {
                ev.prevent_default();
                if let Some(idx) = ctx.active_item_idx.get() {
                    ctx.activate_item(idx);
                }
            }
            Some(Key::Escape) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Closed);
                ctx.active_item_idx.set(None);
                if let Some(btn) = ctx.button_ref.get() {
                    let _ = btn.focus();
                }
            }
            Some(Key::Tab) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Closed);
                ctx.active_item_idx.set(None);
            }
            _ => {}
        }
    };

    // Auto-focus the items container when the menu opens
    Effect::new(move |_| {
        if ctx.state.get().is_open() {
            let items_ref = ctx.items_ref;
            request_animation_frame(move || {
                if let Some(el) = items_ref.get() {
                    let _ = el.focus();
                }
            });
        }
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
                    attr:data-open=""
                    on:keydown=handle_keydown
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
    #[prop(optional, into)] on_select: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<MenuContext>("MenuItem", "Menu");
    let id = generate_id("menu-item");

    let my_index = {
        let idx = ctx.item_count.get_untracked();
        ctx.item_count.update(|c| *c += 1);
        ctx.item_callbacks.update_value(|cbs| cbs.push(on_select));
        idx
    };

    let is_active = move || ctx.active_item_idx.get() == Some(my_index);

    let handle_click = move |_: web_sys::MouseEvent| {
        if !disabled {
            ctx.activate_item(my_index);
        }
    };

    view! {
        <div
            id=id
            role="menuitem"
            tabindex="-1"
            aria-disabled=disabled.to_string()
            attr:data-disabled=disabled.then_some("")
            class:active=is_active
            on:click=handle_click
        >
            {children()}
        </div>
    }
}
