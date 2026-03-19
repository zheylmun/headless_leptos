mod context;

use leptos::prelude::*;
use crate::primitives::controllable::Controllable;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::components::label::LabelContext;
use crate::components::description::DescriptionContext;
use crate::primitives::context::expect_component_context;
use context::{RadioGroupContext, RadioGroupSelectionContext};

#[component]
pub fn RadioGroup<T: Clone + PartialEq + Send + Sync + 'static>(
    #[prop(optional, into)] value: Option<Signal<Option<T>>>,
    #[prop(optional)] default_value: Option<T>,
    #[prop(optional)] on_change: Option<Callback<Option<T>>>,
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let selection = Controllable::new(value, default_value, on_change);
    let registered_values: RwSignal<Vec<T>> = RwSignal::new(Vec::new());

    let option_count = RwSignal::new(0usize);
    let active_idx = RwSignal::new(0usize);

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx.clone());

    let confirm_active = move || {
        let idx = active_idx.get();
        registered_values.with(|vals| {
            if let Some(val) = vals.get(idx) {
                selection.set(Some(val.clone()));
            }
        });
    };

    let ctx = RadioGroupContext {
        option_count,
        active_idx,
        disabled,
    };
    provide_context(ctx);

    let sel_ctx = RadioGroupSelectionContext {
        selection,
        registered_values,
    };
    provide_context(sel_ctx);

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
                confirm_active();
            }
            Some(Key::ArrowUp | Key::ArrowLeft) => {
                ev.prevent_default();
                active_idx.update(|idx| {
                    *idx = idx.checked_sub(1).unwrap_or(count - 1);
                });
                confirm_active();
            }
            Some(Key::Space | Key::Enter) => {
                ev.prevent_default();
                confirm_active();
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
pub fn RadioGroupOption<T: Clone + PartialEq + Send + Sync + 'static>(
    value: T,
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<RadioGroupContext>("RadioGroupOption", "RadioGroup");
    let sel_ctx = expect_component_context::<RadioGroupSelectionContext<T>>("RadioGroupOption", "RadioGroup");

    let my_index = {
        let value_clone = value.clone();
        let idx = sel_ctx.registered_values.try_update(|vals| {
            let idx = vals.len();
            vals.push(value_clone);
            idx
        }).unwrap_or(0);
        ctx.option_count.try_update(|count| {
            *count += 1;
        });
        idx
    };

    let is_active = move || ctx.active_idx.get() == my_index;

    let value_a = value.clone();
    let value_b = value.clone();
    let value_for_click = value.clone();

    let id = generate_id("radio-option");

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx.clone());
    let labelledby = label_ctx.labelledby();
    let describedby = desc_ctx.describedby();

    let is_disabled = disabled || ctx.disabled;

    let handle_click = move |_: web_sys::MouseEvent| {
        if !is_disabled {
            ctx.active_idx.set(my_index);
            sel_ctx.selection.set(Some(value_for_click.clone()));
        }
    };

    view! {
        <div
            id=id
            role="radio"
            tabindex=move || if is_active() && !is_disabled { "0" } else { "-1" }
            aria-checked=move || sel_ctx.selection.with(|s| s.as_ref() == Some(&value_a)).to_string()
            aria-labelledby=move || labelledby.get()
            aria-describedby=move || describedby.get()
            aria-disabled=is_disabled.to_string()
            on:click=handle_click
            attr:data-checked=move || sel_ctx.selection.with(|s| s.as_ref() == Some(&value_b)).then_some("")
            attr:data-active=move || is_active().then_some("")
            attr:data-disabled=is_disabled.then_some("")
        >
            {children()}
        </div>
    }
}
