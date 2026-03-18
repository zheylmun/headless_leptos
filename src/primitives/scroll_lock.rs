pub fn lock_scroll() -> ScrollLockGuard {
    let Some(window) = web_sys::window() else {
        return ScrollLockGuard { previous_overflow: None };
    };
    let Some(document) = window.document() else {
        return ScrollLockGuard { previous_overflow: None };
    };
    let Some(body) = document.body() else {
        return ScrollLockGuard { previous_overflow: None };
    };

    let style = body.style();
    let previous_overflow = style.get_property_value("overflow").ok();

    let _ = style.set_property("overflow", "hidden");

    // Handle iOS scroll lock: set fixed position with current scroll offset
    let scroll_y = window.scroll_y().unwrap_or(0.0);
    let _ = style.set_property("position", "fixed");
    let _ = style.set_property("top", &format!("-{scroll_y}px"));
    let _ = style.set_property("width", "100%");

    ScrollLockGuard { previous_overflow }
}

pub struct ScrollLockGuard {
    previous_overflow: Option<String>,
}

impl Drop for ScrollLockGuard {
    fn drop(&mut self) {
        let Some(window) = web_sys::window() else { return };
        let Some(document) = window.document() else { return };
        let Some(body) = document.body() else { return };

        let style = body.style();

        // Restore scroll position before removing fixed position
        let top = style.get_property_value("top").unwrap_or_default();
        let scroll_y: f64 = top
            .trim_start_matches('-')
            .trim_end_matches("px")
            .parse()
            .unwrap_or(0.0);

        let _ = style.remove_property("position");
        let _ = style.remove_property("top");
        let _ = style.remove_property("width");

        if let Some(ref overflow) = self.previous_overflow {
            let _ = style.set_property("overflow", overflow);
        } else {
            let _ = style.remove_property("overflow");
        }

        window.scroll_to_with_x_and_y(0.0, scroll_y);
    }
}
