use wasm_bindgen::prelude::*;

pub fn request_animation_frame(f: impl FnOnce() + 'static) {
    if let Some(window) = web_sys::window() {
        let closure = Closure::once_into_js(f);
        let _ = window.request_animation_frame(closure.as_ref().unchecked_ref());
    }
}

/// # Panics
///
/// Panics if `duration` exceeds `i32::MAX` milliseconds (~24.8 days).
pub fn set_timeout(f: impl FnOnce() + 'static, duration: std::time::Duration) {
    if let Some(window) = web_sys::window() {
        let closure = Closure::once_into_js(f);
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            i32::try_from(duration.as_millis()).expect("timeout duration exceeds i32::MAX ms"),
        );
    }
}
