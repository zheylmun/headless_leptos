use wasm_bindgen::prelude::*;
use web_sys::EventTarget;

pub fn use_event_listener(
    target: &EventTarget,
    event_name: &'static str,
    handler: impl Fn(web_sys::Event) + 'static,
) {
    let closure = Closure::wrap(Box::new(handler) as Box<dyn Fn(web_sys::Event)>);
    let _ = target
        .add_event_listener_with_callback(event_name, closure.as_ref().unchecked_ref());

    // Leak the closure to prevent deallocation while the listener is active.
    // The listener is cleaned up when the target element is removed from the DOM.
    // TODO(phase3): Implement proper cleanup using Owner disposal tracking.
    closure.forget();
}
