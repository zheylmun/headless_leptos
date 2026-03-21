mod context;

use leptos::prelude::*;
use crate::primitives::click_outside::use_click_outside;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::context::expect_component_context;
use crate::primitives::open_closed::OpenClosedState;
use crate::primitives::timing::{request_animation_frame, set_timeout};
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
    let disabled_items: RwSignal<Vec<bool>> = RwSignal::new(Vec::new());
    let item_labels: RwSignal<Vec<String>> = RwSignal::new(Vec::new());

    let ctx = MenuContext {
        state,
        button_id,
        items_id,
        button_ref,
        items_ref,
        active_item_idx,
        item_count,
        item_callbacks,
        disabled_items,
        item_labels,
    };
    provide_context(ctx);

    let container_ref = NodeRef::<leptos::html::Div>::new();

    use_click_outside(state, container_ref, move || {
        state.set(OpenClosedState::Closed);
        active_item_idx.set(None);
    });

    view! {
        <div
            node_ref=container_ref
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
                ctx.active_item_idx.set(ctx.first_enabled());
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
                ctx.active_item_idx.set(ctx.last_enabled());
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

    // Typeahead search state
    let typeahead_buffer = RwSignal::new(String::new());

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        match Key::from_event(&ev) {
            Some(Key::ArrowDown) => {
                ev.prevent_default();
                let current = ctx.active_item_idx.get();
                ctx.active_item_idx.set(ctx.next_enabled(current, true));
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                let current = ctx.active_item_idx.get();
                ctx.active_item_idx.set(ctx.next_enabled(current, false));
            }
            Some(Key::Home) => {
                ev.prevent_default();
                ctx.active_item_idx.set(ctx.first_enabled());
            }
            Some(Key::End) => {
                ev.prevent_default();
                ctx.active_item_idx.set(ctx.last_enabled());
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
            None => {
                let key = ev.key();
                if key.chars().count() == 1 {
                    typeahead_buffer.update(|buf| buf.push_str(&key));
                    if let Some(idx) = ctx.find_by_prefix(&typeahead_buffer.get()) {
                        ctx.active_item_idx.set(Some(idx));
                    }
                    set_timeout(
                        move || typeahead_buffer.set(String::new()),
                        std::time::Duration::from_millis(350),
                    );
                }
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
            // Reset item registration so indices are correct on each re-render
            ctx.item_count.set(0);
            ctx.item_callbacks.update_value(Vec::clear);
            ctx.disabled_items.update(Vec::clear);
            ctx.item_labels.update(Vec::clear);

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
    /// Text value used for typeahead search. If omitted, the text content
    /// of the rendered element is extracted from the DOM automatically.
    #[prop(optional)] text_value: Option<String>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<MenuContext>("MenuItem", "Menu");
    let id = generate_id("menu-item");

    let has_explicit_label = text_value.is_some();
    let my_index = {
        let idx = ctx.item_count.get_untracked();
        ctx.item_count.update(|c| *c += 1);
        ctx.item_callbacks.update_value(|cbs| cbs.push(on_select));
        ctx.disabled_items.update(|d| d.push(disabled));
        ctx.item_labels
            .update(|labels| labels.push(text_value.unwrap_or_default()));
        idx
    };

    let is_active = move || ctx.active_item_idx.get() == Some(my_index);

    let handle_click = move |_: web_sys::MouseEvent| {
        if !disabled {
            ctx.activate_item(my_index);
        }
    };

    let item_ref = NodeRef::<leptos::html::Div>::new();

    // Auto-extract text content from DOM if no explicit text_value was provided
    if !has_explicit_label {
        item_ref.on_load(move |el| {
            if let Some(text) = el.text_content() {
                let text = text.trim().to_string();
                ctx.item_labels.update(|labels| {
                    if let Some(label) = labels.get_mut(my_index) {
                        *label = text;
                    }
                });
            }
        });
    }

    view! {
        <div
            id=id
            node_ref=item_ref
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
