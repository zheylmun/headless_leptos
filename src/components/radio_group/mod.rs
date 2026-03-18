mod context;

use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::components::label::LabelContext;
use crate::components::description::DescriptionContext;
use context::RadioGroupContext;

#[component]
pub fn RadioGroup<T: Clone + PartialEq + Send + Sync + 'static>(
    #[prop(optional, into)] value: Option<Signal<Option<T>>>,
    #[prop(optional)] default_value: Option<T>,
    #[prop(optional)] on_change: Option<Callback<T>>,
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let selected: RwSignal<Option<T>> = RwSignal::new(default_value);

    if let Some(value_signal) = value {
        Effect::new(move |_| {
            selected.set(value_signal.get());
        });
    }

    let option_count = RwSignal::new(0usize);
    let active_idx = RwSignal::new(0usize);

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx.clone());

    let ctx = RadioGroupContext {
        option_count,
        active_idx,
        disabled,
    };
    provide_context(ctx);

    let _ = (selected, on_change);

    let id = generate_id("radio-group");
    let labelledby = label_ctx.labelledby();
    let describedby = desc_ctx.describedby();

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if disabled {
            return;
        }
        let count = option_count.get();
        if count == 0 {
            return;
        }
        match Key::from_event(&ev) {
            Some(Key::ArrowDown | Key::ArrowRight) => {
                ev.prevent_default();
                active_idx.update(|idx| *idx = (*idx + 1) % count);
            }
            Some(Key::ArrowUp | Key::ArrowLeft) => {
                ev.prevent_default();
                active_idx.update(|idx| {
                    *idx = idx.checked_sub(1).unwrap_or(count - 1);
                });
            }
            Some(Key::Space | Key::Enter) => {
                ev.prevent_default();
                // Selection is handled by the radio option
            }
            _ => {}
        }
    };

    view! {
        <div
            id=id
            role="radiogroup"
            aria-labelledby=move || labelledby.get()
            aria-describedby=move || describedby.get()
            on:keydown=handle_keydown
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
        </div>
    }
}

#[component]
pub fn RadioGroupOption(
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<RadioGroupContext>();

    let my_index = ctx.option_count.try_update(|count| {
        let idx = *count;
        *count += 1;
        idx
    }).unwrap_or(0);

    let is_active = move || ctx.active_idx.get() == my_index;
    let id = generate_id("radio-option");

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx.clone());
    let labelledby = label_ctx.labelledby();
    let describedby = desc_ctx.describedby();

    let is_disabled = disabled || ctx.disabled;

    view! {
        <div
            id=id
            role="radio"
            tabindex=move || if is_active() && !is_disabled { "0" } else { "-1" }
            aria-checked="false"
            aria-labelledby=move || labelledby.get()
            aria-describedby=move || describedby.get()
            aria-disabled=is_disabled.to_string()
            attr:data-active=move || is_active().then_some("")
            attr:data-disabled=is_disabled.then_some("")
        >
            {children()}
        </div>
    }
}
