mod context;

use std::cell::RefCell;
use std::rc::Rc;
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::*;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::context::expect_component_context;
use crate::primitives::open_closed::OpenClosedState;
use context::PopoverContext;

#[component]
pub fn Popover(
    children: Children,
) -> impl IntoView {
    type ClickClosure = Rc<RefCell<Option<Closure<dyn Fn(web_sys::Event)>>>>;

    let state = RwSignal::new(OpenClosedState::Closed);
    let button_id = StoredValue::new(generate_id("popover-button"));
    let panel_id = StoredValue::new(generate_id("popover-panel"));
    let button_ref = NodeRef::<leptos::html::Button>::new();
    let panel_ref = NodeRef::<leptos::html::Div>::new();

    let ctx = PopoverContext {
        state,
        button_id,
        panel_id,
        button_ref,
        panel_ref,
    };
    provide_context(ctx);

    let container_ref = NodeRef::<leptos::html::Div>::new();

    // Close popover on click outside
    let click_closure: ClickClosure =
        Rc::new(RefCell::new(None));
    let cleanup_ref = SendWrapper::new(click_closure.clone());
    on_cleanup(move || {
        if let Some(closure) = cleanup_ref.borrow_mut().take()
            && let Some(window) = web_sys::window()
        {
            let _ = window.remove_event_listener_with_callback_and_bool(
                "pointerdown",
                closure.as_ref().unchecked_ref(),
                true,
            );
        }
    });

    Effect::new(move |_: Option<()>| {
        if let Some(closure) = click_closure.borrow_mut().take()
            && let Some(window) = web_sys::window()
        {
            let _ = window.remove_event_listener_with_callback_and_bool(
                "pointerdown",
                closure.as_ref().unchecked_ref(),
                true,
            );
        }

        if state.get().is_closed() {
            return;
        }

        let container = container_ref.get();
        let new_closure = Closure::wrap(Box::new(move |ev: web_sys::Event| {
            let Some(target) = ev.target() else { return };
            let Ok(target) = target.dyn_into::<web_sys::Node>() else { return };
            if let Some(ref el) = container
                && !el.contains(Some(&target))
            {
                state.set(OpenClosedState::Closed);
            }
        }) as Box<dyn Fn(web_sys::Event)>);

        if let Some(window) = web_sys::window() {
            let _ = window.add_event_listener_with_callback_and_bool(
                "pointerdown",
                new_closure.as_ref().unchecked_ref(),
                true,
            );
        }

        *click_closure.borrow_mut() = Some(new_closure);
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
pub fn PopoverButton(
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<PopoverContext>("PopoverButton", "Popover");

    let toggle = move |_: web_sys::MouseEvent| {
        ctx.state.update(|s| *s = s.toggle());
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if let Some(Key::Escape) = Key::from_event(&ev)
            && ctx.state.get().is_open()
        {
            ev.prevent_default();
            ctx.state.set(OpenClosedState::Closed);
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
pub fn PopoverPanel(
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_component_context::<PopoverContext>("PopoverPanel", "Popover");

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if let Some(Key::Escape) = Key::from_event(&ev) {
            ev.prevent_default();
            ctx.state.set(OpenClosedState::Closed);
            if let Some(btn) = ctx.button_ref.get() {
                let _ = btn.focus();
            }
        }
    };

    let panel_id = ctx.panel_id.get_value();

    move || {
        if ctx.state.get().is_open() {
            ctx.panel_ref.on_load(move |el| {
                let _ = el.focus();
            });
            Some(view! {
                <div
                    id=panel_id.clone()
                    node_ref=ctx.panel_ref
                    tabindex="-1"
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
