mod context;

use leptos::prelude::*;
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
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let state = RwSignal::new(OpenClosedState::Closed);
    let input_id = StoredValue::new(generate_id("combobox-input"));
    let button_id = StoredValue::new(generate_id("combobox-button"));
    let options_id = StoredValue::new(generate_id("combobox-options"));
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let options_ref = NodeRef::<leptos::html::Div>::new();
    let active_option_idx = RwSignal::new(Option::<usize>::None);
    let option_count = RwSignal::new(0usize);
    let query = RwSignal::new(String::new());

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());

    let selection = Controllable::new(value, default_value, on_change);
    let registered_values: RwSignal<Vec<T>> = RwSignal::new(Vec::new());

    let on_confirm = Callback::new(move |_: ()| {
        if let Some(idx) = active_option_idx.get() {
            registered_values.with(|vals| {
                if let Some(val) = vals.get(idx) {
                    selection.set(Some(val.clone()));
                }
            });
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
        query,
        disabled,
        on_confirm,
    };
    provide_context(ctx);

    let sel_ctx = ComboboxSelectionContext {
        selection,
        registered_values,
    };
    provide_context(sel_ctx);

    view! {
        <div
            attr:data-open=move || state.get().is_open().then_some("")
            attr:data-closed=move || state.get().is_closed().then_some("")
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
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
        ctx.state.set(OpenClosedState::Open);
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if ctx.disabled {
            return;
        }
        let count = ctx.option_count.get();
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
                ctx.state.set(OpenClosedState::Open);
                ctx.active_option_idx.update(|idx| {
                    *idx = Some(match *idx {
                        Some(i) if count > 0 => (i + 1) % count,
                        _ => 0,
                    });
                });
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
                ctx.active_option_idx.update(|idx| {
                    *idx = Some(match *idx {
                        Some(i) if i > 0 => i - 1,
                        _ if count > 0 => count - 1,
                        _ => 0,
                    });
                });
            }
            Some(Key::Home) => {
                ev.prevent_default();
                ctx.active_option_idx.set(Some(0));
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
            disabled=ctx.disabled
            on:input=handle_input
            on:keydown=handle_keydown
            attr:data-open=move || ctx.state.get().is_open().then_some("")
            attr:data-closed=move || ctx.state.get().is_closed().then_some("")
            attr:data-disabled=ctx.disabled.then_some("")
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
        if !ctx.disabled {
            ctx.state.update(|s| *s = s.toggle());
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
            disabled=ctx.disabled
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
pub fn ComboboxOption<T: Clone + PartialEq + Send + Sync + 'static>(
    value: T,
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<ComboboxContext>("ComboboxOption", "Combobox");
    let sel_ctx = expect_component_context::<ComboboxSelectionContext<T>>("ComboboxOption", "Combobox");
    let id = generate_id("combobox-option");

    let my_index = {
        let value_clone = value.clone();
        let idx = sel_ctx.registered_values.try_update(|vals| {
            let idx = vals.len();
            vals.push(value_clone);
            idx
        }).unwrap_or(0);
        ctx.option_count.update(|c| *c += 1);
        idx
    };

    let value_a = value.clone();
    let value_b = value.clone();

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
            on:click=handle_click
        >
            {children()}
        </div>
    }
}
