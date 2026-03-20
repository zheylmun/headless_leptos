use leptos::prelude::on_cleanup;
use send_wrapper::SendWrapper;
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

    let target = SendWrapper::new(target.clone());
    let closure = SendWrapper::new(closure);
    on_cleanup(move || {
        let _ = target.remove_event_listener_with_callback(
            event_name,
            closure.as_ref().unchecked_ref(),
        );
    });
}
