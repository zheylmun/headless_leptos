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
    #[prop(optional, into)] disabled: Signal<bool>,
    /// When provided, renders a hidden input for native form submission.
    #[prop(optional)] name: Option<String>,
    children: Children,
) -> impl IntoView {
    let selection = Controllable::new(value, default_value, on_change);
    let registered_values: RwSignal<Vec<T>> = RwSignal::new(Vec::new());
    let form_values: RwSignal<Vec<String>> = RwSignal::new(Vec::new());

    let option_count = RwSignal::new(0usize);
    let active_idx = RwSignal::new(0usize);

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx.clone());

    let on_confirm = Callback::new(move |(): ()| {
        let idx = active_idx.get();
        registered_values.with(|vals| {
            if let Some(val) = vals.get(idx) {
                selection.set(Some(val.clone()));
            }
        });
    });

    let ctx = RadioGroupContext {
        option_count,
        active_idx,
        disabled,
        on_confirm,
    };
    provide_context(ctx);

    let sel_ctx = RadioGroupSelectionContext {
        selection,
        registered_values,
        form_values,
    };
    provide_context(sel_ctx);

    let id = generate_id("radio-group");
    let labelledby = label_ctx.labelledby();
    let describedby = desc_ctx.describedby();

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if disabled.get() {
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
                on_confirm.run(());
            }
            Some(Key::ArrowUp | Key::ArrowLeft) => {
                ev.prevent_default();
                active_idx.update(|idx| {
                    *idx = idx.checked_sub(1).unwrap_or(count - 1);
                });
                on_confirm.run(());
            }
            Some(Key::Space | Key::Enter) => {
                ev.prevent_default();
                on_confirm.run(());
            }
            _ => {}
        }
    };

    // Derive the form value of the currently selected option
    let selected_form_value = Memo::new(move |_| {
        selection.with(|sel| {
            sel.as_ref().and_then(|selected| {
                registered_values.with(|vals| {
                    let idx = vals.iter().position(|v| v == selected)?;
                    form_values.with(|fv| fv.get(idx).cloned())
                })
            })
        })
    });

    view! {
        <div
            id=id
            role="radiogroup"
            aria-labelledby=move || labelledby.get()
            aria-describedby=move || describedby.get()
            on:keydown=handle_keydown
            attr:data-disabled=move || disabled.get().then_some("")
        >
            {children()}
            {name.map(|name| view! {
                <input
                    type="hidden"
                    name=name
                    value=move || selected_form_value.get().unwrap_or_default()
                />
            })}
        </div>
    }
}

#[component]
pub fn RadioGroupOption<T: Clone + PartialEq + Send + Sync + 'static>(
    value: T,
    #[prop(optional)] disabled: bool,
    /// String value submitted in forms when this option is selected.
    #[prop(optional)] form_value: Option<String>,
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
        sel_ctx
            .form_values
            .update(|fv| fv.push(form_value.unwrap_or_default()));
        idx
    };

    let is_active = move || ctx.active_idx.get() == my_index;

    let value_a = value.clone();
    let value_b = value.clone();

    let id = generate_id("radio-option");

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx.clone());
    let labelledby = label_ctx.labelledby();
    let describedby = desc_ctx.describedby();

    let is_disabled = move || disabled || ctx.disabled.get();

    let handle_click = move |_: web_sys::MouseEvent| {
        if !is_disabled() {
            ctx.active_idx.set(my_index);
            ctx.on_confirm.run(());
        }
    };

    view! {
        <div
            id=id
            role="radio"
            tabindex=move || if is_active() && !is_disabled() { "0" } else { "-1" }
            aria-checked=move || sel_ctx.selection.with(|s| s.as_ref() == Some(&value_a)).to_string()
            aria-labelledby=move || labelledby.get()
            aria-describedby=move || describedby.get()
            aria-disabled=move || is_disabled().to_string()
            on:click=handle_click
            class:checked=move || sel_ctx.selection.with(|s| s.as_ref() == Some(&value_b))
            class:active=is_active
            attr:data-disabled=move || is_disabled().then_some("")
        >
            {children()}
        </div>
    }
}
