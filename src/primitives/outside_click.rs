use wasm_bindgen::prelude::*;

pub fn use_outside_click(
    containers: Vec<web_sys::Element>,
    handler: impl Fn(web_sys::Event) + 'static,
) {
    let handler = std::rc::Rc::new(handler);
    let containers = std::rc::Rc::new(containers);

    let handler_clone = handler.clone();
    let containers_clone = containers.clone();

    let on_pointer_down = Closure::wrap(Box::new(move |ev: web_sys::Event| {
        if ev.default_prevented() {
            return;
        }

        let target = ev.target();
        let Some(target) = target else { return };
        let Ok(target) = target.dyn_into::<web_sys::Node>() else { return };

        let is_inside = containers_clone.iter().any(|container| container.contains(Some(&target)));
        if !is_inside {
            handler_clone(ev);
        }
    }) as Box<dyn Fn(web_sys::Event)>);

    if let Some(window) = web_sys::window() {
        let _ = window.add_event_listener_with_callback_and_bool(
            "pointerdown",
            on_pointer_down.as_ref().unchecked_ref(),
            true,
        );
        on_pointer_down.forget();
    }

    // Handle iframe focus loss
    let handler_clone = handler.clone();
    let containers_clone = containers.clone();

    let on_focus_out = Closure::wrap(Box::new(move |ev: web_sys::Event| {
        let Some(window) = web_sys::window() else { return };
        let Some(document) = window.document() else { return };

        // When an iframe is focused, the window receives a blur event.
        // Check if the newly focused element (via document.activeElement) is inside any container.
        if let Some(active) = document.active_element() {
            let active_node: &web_sys::Node = active.as_ref();
            let is_inside = containers_clone.iter().any(|c| c.contains(Some(active_node)));
            if !is_inside {
                handler_clone(ev);
            }
        }
    }) as Box<dyn Fn(web_sys::Event)>);

    if let Some(window) = web_sys::window() {
        let _ = window.add_event_listener_with_callback(
            "blur",
            on_focus_out.as_ref().unchecked_ref(),
        );
        on_focus_out.forget();
    }
}
