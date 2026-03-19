use wasm_bindgen::prelude::*;

pub fn request_animation_frame(f: impl FnOnce() + 'static) {
    if let Some(window) = web_sys::window() {
        let closure = Closure::once_into_js(f);
        let _ = window.request_animation_frame(closure.as_ref().unchecked_ref());
    }
}

pub fn set_timeout(f: impl FnOnce() + 'static, duration: std::time::Duration) {
    if let Some(window) = web_sys::window() {
        let closure = Closure::once_into_js(f);
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            duration.as_millis() as i32,
        );
    }
}
