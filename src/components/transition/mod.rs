use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionState {
    Enter,
    EnterFrom,
    EnterTo,
    Leave,
    LeaveFrom,
    LeaveTo,
    Idle,
}

#[component]
pub fn Transition(
    #[prop(into)] show: Signal<bool>,
    #[prop(optional)] enter: Option<String>,
    #[prop(optional)] enter_from: Option<String>,
    #[prop(optional)] enter_to: Option<String>,
    #[prop(optional)] leave: Option<String>,
    #[prop(optional)] leave_from: Option<String>,
    #[prop(optional)] leave_to: Option<String>,
    /// Duration in milliseconds for the leave transition before hiding the element.
    #[prop(optional)] duration_ms: Option<u64>,
    children: ChildrenFn,
) -> impl IntoView {
    let is_visible = RwSignal::new(show.get_untracked());
    let transition_classes = RwSignal::new(String::new());

    let enter = StoredValue::new(enter.unwrap_or_default());
    let enter_from = StoredValue::new(enter_from.unwrap_or_default());
    let enter_to = StoredValue::new(enter_to.unwrap_or_default());
    let leave = StoredValue::new(leave.unwrap_or_default());
    let leave_from = StoredValue::new(leave_from.unwrap_or_default());
    let leave_to = StoredValue::new(leave_to.unwrap_or_default());

    Effect::new(move |prev: Option<bool>| {
        let showing = show.get();
        let was_showing = prev.unwrap_or(showing);

        if showing && !was_showing {
            // Enter transition
            is_visible.set(true);
            transition_classes.set(format!(
                "{} {}",
                enter.get_value(),
                enter_from.get_value()
            ));
            // After a frame, switch to enter_to
            request_animation_frame(move || {
                transition_classes.set(format!(
                    "{} {}",
                    enter.get_value(),
                    enter_to.get_value()
                ));
            });
        } else if !showing && was_showing {
            // Leave transition
            transition_classes.set(format!(
                "{} {}",
                leave.get_value(),
                leave_from.get_value()
            ));
            request_animation_frame(move || {
                transition_classes.set(format!(
                    "{} {}",
                    leave.get_value(),
                    leave_to.get_value()
                ));
            });
            // After transition ends, hide.
            // For now, use a simple timeout. Proper implementation would listen to transitionend.
            set_timeout(
                move || {
                    if !show.get_untracked() {
                        is_visible.set(false);
                    }
                },
                std::time::Duration::from_millis(duration_ms.unwrap_or(150)),
            );
        }

        showing
    });

    move || {
        if is_visible.get() {
            Some(view! {
                <div class=move || transition_classes.get()>
                    {children()}
                </div>
            })
        } else {
            None
        }
    }
}

fn request_animation_frame(f: impl FnOnce() + 'static) {
    use wasm_bindgen::prelude::*;
    if let Some(window) = web_sys::window() {
        let closure = Closure::once_into_js(f);
        let _ = window.request_animation_frame(closure.as_ref().unchecked_ref());
    }
}

fn set_timeout(f: impl FnOnce() + 'static, duration: std::time::Duration) {
    use wasm_bindgen::prelude::*;
    if let Some(window) = web_sys::window() {
        let closure = Closure::once_into_js(f);
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            duration.as_millis() as i32,
        );
    }
}
