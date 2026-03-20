mod context;

use std::cell::RefCell;
use std::rc::Rc;
use leptos::prelude::*;
use leptos::portal::Portal;
use send_wrapper::SendWrapper;
use wasm_bindgen::JsCast;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::open_closed::OpenClosedState;
use crate::primitives::focus::{focus_in, FocusDirection, FocusResult};
use crate::primitives::scroll_lock::lock_scroll;
use crate::primitives::inert::InertGuard;
use crate::components::label::LabelContext;
use crate::components::description::DescriptionContext;
use crate::primitives::context::expect_component_context;
use context::DialogContext;

type Guards = (
    crate::primitives::scroll_lock::ScrollLockGuard,
    Option<InertGuard>,
);

#[component]
pub fn Dialog(
    #[prop(into)] open: Signal<bool>,
    on_close: Callback<bool>,
    #[prop(optional)] id: Option<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let id = StoredValue::new(id.unwrap_or_else(|| generate_id("dialog")));
    let state = RwSignal::new(OpenClosedState::from(open.get_untracked()));

    Effect::new(move |_| {
        state.set(OpenClosedState::from(open.get()));
    });

    let panel_id = StoredValue::new(generate_id("dialog-panel"));
    let title_id = StoredValue::new(generate_id("dialog-title"));
    let panel_ref = NodeRef::<leptos::html::Div>::new();

    let label_ctx = LabelContext::new();
    let desc_ctx = DescriptionContext::new();
    provide_context(label_ctx.clone());
    provide_context(desc_ctx.clone());

    let ctx = DialogContext {
        state,
        panel_id,
        title_id,
        panel_ref,
        on_close,
    };
    provide_context(ctx);

    let close = move || {
        on_close.run(false);
    };

    let dialog_ref = NodeRef::<leptos::html::Div>::new();

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        match Key::from_event(&ev) {
            Some(Key::Escape) => {
                ev.prevent_default();
                ev.stop_propagation();
                close();
            }
            Some(Key::Tab) => {
                ev.prevent_default();
                if let Some(container) = dialog_ref.get() {
                    let container_el: &web_sys::Element = container.as_ref();
                    if ev.shift_key() {
                        let result = focus_in(container_el, FocusDirection::Previous);
                        if matches!(result, FocusResult::Underflow | FocusResult::Error) {
                            focus_in(container_el, FocusDirection::Last);
                        }
                    } else {
                        let result = focus_in(container_el, FocusDirection::Next);
                        if matches!(result, FocusResult::Overflow | FocusResult::Error) {
                            focus_in(container_el, FocusDirection::First);
                        }
                    }
                }
            }
            _ => {}
        }
    };

    let describedby = desc_ctx.describedby();

    // Guards and focus restoration state, shared between render closure and on_cleanup.
    // SendWrapper is needed because Rc<RefCell<...>> is !Send, but Leptos render
    // closures and on_cleanup require Send.
    let guards = SendWrapper::new(Rc::new(RefCell::new(Option::<Guards>::None)));
    let previous_focus =
        SendWrapper::new(Rc::new(RefCell::new(Option::<web_sys::HtmlElement>::None)));

    let cleanup_guards = guards.clone();
    let cleanup_focus = previous_focus.clone();
    on_cleanup(move || {
        cleanup_guards.borrow_mut().take();
        if let Some(el) = cleanup_focus.borrow_mut().take() {
            let _ = el.focus();
        }
    });

    move || {
        if state.get().is_open() {
            // Save active element for focus restoration
            if previous_focus.borrow().is_none() {
                let active = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.active_element())
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
                *previous_focus.borrow_mut() = active;
            }

            // Lock scroll and prepare guards (InertGuard added after mount)
            if guards.borrow().is_none() {
                let scroll_guard = lock_scroll();
                *guards.borrow_mut() = Some((scroll_guard, None));
            }

            // Set up initial focus and inert guard after element mounts
            let inert_guards = guards.clone();
            dialog_ref.on_load(move |el| {
                // Initial focus: try first focusable child, fall back to container
                let container_el: &web_sys::Element = el.as_ref();
                if focus_in(container_el, FocusDirection::First) != FocusResult::Success {
                    let _ = el.focus();
                }

                // Mark siblings inert (walk up to portal container).
                // Use a single borrow_mut to avoid RefCell double-borrow panic.
                let mut guard_ref = inert_guards.borrow_mut();
                if let Some(ref mut g) = *guard_ref
                    && g.1.is_none()
                    && let Some(portal_container) = container_el.parent_element()
                {
                    g.1 = Some(InertGuard::new(&[portal_container]));
                }
            });

            let children = children.clone();
            Some(view! {
                <Portal>
                    <div
                        id=id.get_value()
                        node_ref=dialog_ref
                        role="dialog"
                        tabindex="-1"
                        aria-modal="true"
                        aria-labelledby=title_id.get_value()
                        aria-describedby=move || describedby.get()
                        on:keydown=handle_keydown
                        attr:data-open=""
                        style:outline="none"
                    >
                        {children()}
                    </div>
                </Portal>
            })
        } else {
            // Drop guards (restores scroll, un-inerts siblings)
            guards.borrow_mut().take();

            // Restore focus to previously active element
            if let Some(el) = previous_focus.borrow_mut().take() {
                let _ = el.focus();
            }

            None
        }
    }
}

#[component]
pub fn DialogPanel(
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<DialogContext>("DialogPanel", "Dialog");
    let panel_id = ctx.panel_id.get_value();

    view! {
        <div
            id=panel_id
            node_ref=ctx.panel_ref
            attr:data-open=""
        >
            {children()}
        </div>
    }
}

#[component]
pub fn DialogTitle(
    #[prop(optional)] id: Option<String>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<DialogContext>("DialogTitle", "Dialog");
    let id = id.unwrap_or_else(|| ctx.title_id.get_value());

    view! {
        <h2 id=id>
            {children()}
        </h2>
    }
}

#[component]
pub fn DialogBackdrop(
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_component_context::<DialogContext>("DialogBackdrop", "Dialog");

    let handle_click = move |_: web_sys::MouseEvent| {
        ctx.on_close.run(false);
    };

    view! {
        <div
            aria-hidden="true"
            on:click=handle_click
            attr:data-open=move || ctx.state.get().is_open().then_some("")
            attr:data-closed=move || ctx.state.get().is_closed().then_some("")
        >
            {children.map(|c| c())}
        </div>
    }
}
