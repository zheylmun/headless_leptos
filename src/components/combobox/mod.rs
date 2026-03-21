mod context;

use std::cell::RefCell;
use std::rc::Rc;
use leptos::prelude::*;
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::*;
use crate::primitives::controllable::Controllable;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::open_closed::OpenClosedState;
use crate::components::label::LabelContext;
use crate::primitives::context::expect_component_context;
use context::{ComboboxContext, ComboboxSelectionContext};

#[component]
pub fn Combobox<T: Clone + PartialEq + Send + Sync + 'static>(
    #[prop(optional, into)] value: Option<Signal<Option<T>>>,
    #[prop(optional)] default_value: Option<T>,
    #[prop(optional)] on_change: Option<Callback<Option<T>>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// When provided, renders a hidden input for native form submission.
    #[prop(optional)] name: Option<String>,
    children: Children,
) -> impl IntoView {
    type ClickClosure = Rc<RefCell<Option<Closure<dyn Fn(web_sys::Event)>>>>;

    let state = RwSignal::new(OpenClosedState::Closed);
    let input_id = StoredValue::new(generate_id("combobox-input"));
    let button_id = StoredValue::new(generate_id("combobox-button"));
    let options_id = StoredValue::new(generate_id("combobox-options"));
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let options_ref = NodeRef::<leptos::html::Div>::new();
    let active_option_idx = RwSignal::new(Option::<usize>::None);
    let option_count = RwSignal::new(0usize);
    let option_labels: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    let disabled_options: RwSignal<Vec<bool>> = RwSignal::new(Vec::new());
    let query = RwSignal::new(String::new());

    let visible_indices = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        let count = option_count.get();
        if q.is_empty() {
            return (0..count).collect::<Vec<_>>();
        }
        option_labels.with(|labels| {
            labels
                .iter()
                .enumerate()
                .filter(|(_, label)| label.to_lowercase().contains(&q))
                .map(|(i, _)| i)
                .collect()
        })
    });

    // Reset active index when the active option becomes hidden by filtering
    Effect::new(move |_| {
        let visible = visible_indices.get();
        if let Some(idx) = active_option_idx.get()
            && !visible.contains(&idx)
        {
            active_option_idx.set(visible.first().copied());
        }
    });

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());

    let selection = Controllable::new(value, default_value, on_change);
    let registered_values: RwSignal<Vec<T>> = RwSignal::new(Vec::new());
    let form_values: RwSignal<Vec<String>> = RwSignal::new(Vec::new());

    // Clear option registrations when the dropdown closes so they
    // re-register fresh on next open (ComboboxOptions is conditionally
    // rendered, so its children are recreated each time).
    Effect::new(move |_| {
        if state.get().is_closed() {
            option_count.set(0);
            option_labels.set(Vec::new());
            disabled_options.set(Vec::new());
            registered_values.set(Vec::new());
            form_values.set(Vec::new());
        }
    });

    let on_confirm = Callback::new(move |(): ()| {
        if let Some(idx) = active_option_idx.get() {
            let is_disabled = disabled_options.with(|d| d.get(idx).copied().unwrap_or(false));
            if is_disabled {
                return;
            }
            registered_values.with(|vals| {
                if let Some(val) = vals.get(idx) {
                    selection.set(Some(val.clone()));
                }
            });
            let label = option_labels.with(|labels| {
                labels.get(idx).cloned().unwrap_or_default()
            });
            query.set(label.clone());
            if let Some(input) = input_ref.get() {
                input.set_value(&label);
            }
            state.set(OpenClosedState::Closed);
            active_option_idx.set(None);
            if let Some(input) = input_ref.get() {
                let _ = input.focus();
            }
        }
    });

    let ctx = ComboboxContext {
        state,
        input_id,
        button_id,
        options_id,
        input_ref,
        options_ref,
        active_option_idx,
        option_count,
        option_labels,
        disabled_options,
        visible_indices,
        query,
        disabled,
        on_confirm,
    };
    provide_context(ctx);

    let sel_ctx = ComboboxSelectionContext {
        selection,
        registered_values,
        form_values,
    };
    provide_context(sel_ctx);

    let container_ref = NodeRef::<leptos::html::Div>::new();

    // Close combobox on click outside
    let click_closure: ClickClosure =
        Rc::new(RefCell::new(None));
    let cleanup_ref = SendWrapper::new(click_closure.clone());
    on_cleanup(move || {
        if let Some(closure) = cleanup_ref.borrow_mut().take()
            && let Some(window) = web_sys::window()
        {
            let _ = window.remove_event_listener_with_callback_and_bool(
                "pointerdown",
                closure.as_ref().unchecked_ref(),
                true,
            );
        }
    });

    Effect::new(move |_: Option<()>| {
        if let Some(closure) = click_closure.borrow_mut().take()
            && let Some(window) = web_sys::window()
        {
            let _ = window.remove_event_listener_with_callback_and_bool(
                "pointerdown",
                closure.as_ref().unchecked_ref(),
                true,
            );
        }

        if state.get().is_closed() {
            return;
        }

        let container = container_ref.get();
        let new_closure = Closure::wrap(Box::new(move |ev: web_sys::Event| {
            let Some(target) = ev.target() else { return };
            let Ok(target) = target.dyn_into::<web_sys::Node>() else { return };
            if let Some(ref el) = container
                && !el.contains(Some(&target))
            {
                state.set(OpenClosedState::Closed);
                active_option_idx.set(None);
            }
        }) as Box<dyn Fn(web_sys::Event)>);

        if let Some(window) = web_sys::window() {
            let _ = window.add_event_listener_with_callback_and_bool(
                "pointerdown",
                new_closure.as_ref().unchecked_ref(),
                true,
            );
        }

        *click_closure.borrow_mut() = Some(new_closure);
    });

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
            node_ref=container_ref
            attr:data-open=move || state.get().is_open().then_some("")
            attr:data-closed=move || state.get().is_closed().then_some("")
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
pub fn ComboboxInput(
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_component_context::<ComboboxContext>("ComboboxInput", "Combobox");

    let handle_input = move |ev: web_sys::Event| {
        use wasm_bindgen::JsCast;
        if let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) {
            ctx.query.set(input.value());
        }
        ctx.active_option_idx.set(None);
        if ctx.state.get().is_closed() {
            ctx.state.set(OpenClosedState::Open);
        }
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if ctx.disabled.get() {
            return;
        }
        match Key::from_event(&ev) {
            Some(Key::Escape) => {
                if ctx.state.get().is_open() {
                    ev.prevent_default();
                    ctx.state.set(OpenClosedState::Closed);
                }
            }
            Some(Key::Enter) => {
                ev.prevent_default();
                if ctx.state.get().is_open() {
                    ctx.on_confirm.run(());
                }
            }
            Some(Key::ArrowDown) => {
                ev.prevent_default();
                if ctx.state.get().is_closed() {
                    ctx.state.set(OpenClosedState::Open);
                }
                let navigable = navigable_indices(&ctx);
                if !navigable.is_empty() {
                    let current_pos = ctx
                        .active_option_idx
                        .get()
                        .and_then(|idx| navigable.iter().position(|&i| i == idx));
                    let next = match current_pos {
                        Some(pos) => navigable[(pos + 1) % navigable.len()],
                        None => navigable[0],
                    };
                    ctx.active_option_idx.set(Some(next));
                }
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                if ctx.state.get().is_closed() {
                    ctx.state.set(OpenClosedState::Open);
                }
                let navigable = navigable_indices(&ctx);
                if !navigable.is_empty() {
                    let current_pos = ctx
                        .active_option_idx
                        .get()
                        .and_then(|idx| navigable.iter().position(|&i| i == idx));
                    let prev = match current_pos {
                        Some(pos) if pos > 0 => navigable[pos - 1],
                        Some(_) | None => *navigable.last().unwrap(),
                    };
                    ctx.active_option_idx.set(Some(prev));
                }
            }
            Some(Key::Home) => {
                ev.prevent_default();
                let navigable = navigable_indices(&ctx);
                ctx.active_option_idx.set(navigable.first().copied());
            }
            _ => {}
        }
    };

    let input_id = ctx.input_id.get_value();
    let options_id = ctx.options_id.get_value();
    let labelledby = expect_context::<LabelContext>().labelledby();
    view! {
        <input
            id=input_id
            node_ref=ctx.input_ref
            type="text"
            role="combobox"
            aria-autocomplete="list"
            aria-expanded=move || ctx.state.get().is_open().to_string()
            aria-controls=options_id
            aria-labelledby=move || labelledby.get()
            disabled=move || ctx.disabled.get()
            on:input=handle_input
            on:keydown=handle_keydown
            attr:data-open=move || ctx.state.get().is_open().then_some("")
            attr:data-closed=move || ctx.state.get().is_closed().then_some("")
            attr:data-disabled=move || ctx.disabled.get().then_some("")
        />
        {children.map(|c| c())}
    }
}

#[component]
pub fn ComboboxButton(
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<ComboboxContext>("ComboboxButton", "Combobox");

    let toggle = move |_: web_sys::MouseEvent| {
        if !ctx.disabled.get() {
            ctx.state.update(|s| *s = s.toggle());
            if let Some(input) = ctx.input_ref.get() {
                let _ = input.focus();
            }
        }
    };

    let button_id = ctx.button_id.get_value();

    view! {
        <button
            id=button_id
            type="button"
            tabindex="-1"
            aria-haspopup="listbox"
            aria-expanded=move || ctx.state.get().is_open().to_string()
            disabled=move || ctx.disabled.get()
            on:click=toggle
            attr:data-open=move || ctx.state.get().is_open().then_some("")
            attr:data-closed=move || ctx.state.get().is_closed().then_some("")
        >
            {children()}
        </button>
    }
}

#[component]
pub fn ComboboxOptions(
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_component_context::<ComboboxContext>("ComboboxOptions", "Combobox");
    let options_id = ctx.options_id.get_value();
    let input_id = ctx.input_id.get_value();

    move || {
        if ctx.state.get().is_open() {
            let options_id = options_id.clone();
            let input_id = input_id.clone();
            Some(view! {
                <div
                    id=options_id
                    node_ref=ctx.options_ref
                    role="listbox"
                    aria-labelledby=input_id
                    attr:data-open=""
                >
                    {children()}
                </div>
            })
        } else {
            None
        }
    }
}

#[component]
pub fn ComboboxOption<T: Clone + PartialEq + Send + Sync + std::fmt::Display + 'static>(
    value: T,
    #[prop(optional)] disabled: bool,
    /// String value submitted in forms when this option is selected.
    #[prop(optional)] form_value: Option<String>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<ComboboxContext>("ComboboxOption", "Combobox");
    let sel_ctx = expect_component_context::<ComboboxSelectionContext<T>>("ComboboxOption", "Combobox");
    let id = generate_id("combobox-option");

    let my_index = {
        let value_clone = value.clone();
        let label = value.to_string();
        let idx = sel_ctx.registered_values.try_update(|vals| {
            let idx = vals.len();
            vals.push(value_clone);
            idx
        }).unwrap_or(0);
        ctx.option_count.update(|c| *c += 1);
        ctx.option_labels.update(|labels| labels.push(label));
        ctx.disabled_options.update(|d| d.push(disabled));
        sel_ctx
            .form_values
            .update(|fv| fv.push(form_value.unwrap_or_default()));
        idx
    };

    let value_a = value.clone();
    let value_b = value.clone();

    let is_visible = move || ctx.visible_indices.with(|vis| vis.contains(&my_index));
    let is_active = move || ctx.active_option_idx.get() == Some(my_index);

    let handle_click = move |_: web_sys::MouseEvent| {
        if !disabled {
            ctx.active_option_idx.set(Some(my_index));
            ctx.on_confirm.run(());
        }
    };

    view! {
        <div
            id=id
            role="option"
            aria-selected=move || sel_ctx.selection.with(|s| s.as_ref() == Some(&value_a)).to_string()
            aria-disabled=disabled.to_string()
            class:selected=move || sel_ctx.selection.with(|s| s.as_ref() == Some(&value_b))
            class:active=is_active
            attr:data-disabled=disabled.then_some("")
            style:display=move || if is_visible() { "" } else { "none" }
            on:click=handle_click
        >
            {children()}
        </div>
    }
}

/// Returns visible indices that are not disabled — the set of options
/// reachable by keyboard navigation.
fn navigable_indices(ctx: &ComboboxContext) -> Vec<usize> {
    let visible = ctx.visible_indices.get();
    ctx.disabled_options.with(|disabled| {
        visible
            .into_iter()
            .filter(|&i| !disabled.get(i).copied().unwrap_or(false))
            .collect()
    })
}
