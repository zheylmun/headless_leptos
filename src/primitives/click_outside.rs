use std::cell::RefCell;
use std::rc::Rc;
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::*;
use crate::primitives::open_closed::OpenClosedState;

/// Sets up a reactive click-outside listener that calls `on_outside_click`
/// when a pointerdown event occurs outside the container element.
///
/// The listener is only active while `state` is `Open`, and is properly
/// cleaned up between state transitions and on component unmount.
pub fn use_click_outside(
    state: RwSignal<OpenClosedState>,
    container_ref: NodeRef<leptos::html::Div>,
    on_outside_click: impl Fn() + Send + Sync + Copy + 'static,
) {
    type ClickClosure = Rc<RefCell<Option<Closure<dyn Fn(web_sys::Event)>>>>;

    let click_closure: ClickClosure = Rc::new(RefCell::new(None));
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
                on_outside_click();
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
}
