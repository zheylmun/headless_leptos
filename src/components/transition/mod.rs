use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use crate::primitives::timing::{request_animation_frame, set_timeout};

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
    /// If omitted, the component listens for the `transitionend` DOM event instead.
    /// When provided alongside `transitionend`, acts as a fallback timeout.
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

    let wrapper_ref = NodeRef::<leptos::html::Div>::new();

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

            // Listen for transitionend to detect when animation completes
            if let Some(el) = wrapper_ref.get() {
                let target: &web_sys::EventTarget = el.as_ref();
                let closure = Closure::once_into_js(move |_: web_sys::Event| {
                    if !show.get_untracked() {
                        is_visible.set(false);
                    }
                });
                let opts = web_sys::AddEventListenerOptions::new();
                opts.set_once(true);
                let _ = target
                    .add_event_listener_with_callback_and_add_event_listener_options(
                        "transitionend",
                        closure.as_ref().unchecked_ref(),
                        &opts,
                    );
            }

            // Fallback timeout if duration_ms is provided, or if the element
            // wasn't available for the transitionend listener
            if let Some(ms) = duration_ms {
                set_timeout(
                    move || {
                        if !show.get_untracked() {
                            is_visible.set(false);
                        }
                    },
                    std::time::Duration::from_millis(ms),
                );
            }
        }

        showing
    });

    move || {
        if is_visible.get() {
            Some(view! {
                <div node_ref=wrapper_ref class=move || transition_classes.get()>
                    {children()}
                </div>
            })
        } else {
            None
        }
    }
}
