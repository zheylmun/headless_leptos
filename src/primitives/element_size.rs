use leptos::prelude::on_cleanup;
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::*;

pub struct ElementSize {
    pub width: f64,
    pub height: f64,
}

/// # Panics
///
/// Panics if `ResizeObserver` is not available in the browser.
pub fn observe_element_size(
    element: &web_sys::Element,
    callback: impl Fn(ElementSize) + 'static,
) {
    let cb = Closure::wrap(Box::new(move |entries: web_sys::js_sys::Array, _observer: JsValue| {
        for entry in entries.iter() {
            let entry: web_sys::ResizeObserverEntry = entry.unchecked_into::<web_sys::ResizeObserverEntry>();
            let rect = entry.content_rect();
            callback(ElementSize {
                width: rect.width(),
                height: rect.height(),
            });
        }
    }) as Box<dyn Fn(web_sys::js_sys::Array, JsValue)>);

    let observer = web_sys::ResizeObserver::new(cb.as_ref().unchecked_ref())
        .expect("ResizeObserver should be available");
    observer.observe(element);

    let observer = SendWrapper::new(observer);
    let cb = SendWrapper::new(cb);
    on_cleanup(move || {
        observer.disconnect();
        drop(cb);
    });
}
