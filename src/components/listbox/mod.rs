mod context;

use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::open_closed::OpenClosedState;
use crate::components::label::LabelContext;
use context::ListboxContext;

#[component]
pub fn Listbox<T: Clone + PartialEq + Send + Sync + 'static>(
    #[prop(optional, into)] value: Option<Signal<Option<T>>>,
    #[prop(optional)] default_value: Option<T>,
    #[prop(optional)] on_change: Option<Callback<Option<T>>>,
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let state = RwSignal::new(OpenClosedState::Closed);
    let button_id = StoredValue::new(generate_id("listbox-button"));
    let options_id = StoredValue::new(generate_id("listbox-options"));
    let button_ref = NodeRef::<leptos::html::Button>::new();
    let options_ref = NodeRef::<leptos::html::Div>::new();
    let active_option_idx = RwSignal::new(Option::<usize>::None);
    let search_query = RwSignal::new(String::new());

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());

    // Store selected value as a type-erased signal
    let selected: RwSignal<Option<T>> = RwSignal::new(default_value);

    if let Some(value_signal) = value {
        Effect::new(move |_| {
            selected.set(value_signal.get());
        });
    }

    let ctx = ListboxContext {
        state,
        button_id,
        options_id,
        button_ref,
        options_ref,
        active_option_idx,
        disabled,
    };
    provide_context(ctx);

    let _ = (selected, on_change, search_query);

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
pub fn ListboxButton(
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<ListboxContext>();

    let toggle = move |_: web_sys::MouseEvent| {
        if !ctx.disabled {
            ctx.state.update(|s| *s = s.toggle());
        }
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if ctx.disabled {
            return;
        }
        match Key::from_event(&ev) {
            Some(Key::Enter | Key::Space | Key::ArrowDown) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
                ctx.active_option_idx.set(Some(0));
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
            }
            _ => {}
        }
    };

    let button_id = ctx.button_id.get_value();
    let options_id = ctx.options_id.get_value();
    let labelledby = expect_context::<LabelContext>().labelledby();

    view! {
        <button
            id=button_id
            node_ref=ctx.button_ref
            type="button"
            aria-haspopup="listbox"
            aria-expanded=move || ctx.state.get().is_open().to_string()
            aria-controls=options_id
            aria-labelledby=move || labelledby.get()
            disabled=ctx.disabled
            on:click=toggle
            on:keydown=handle_keydown
            attr:data-open=move || ctx.state.get().is_open().then_some("")
            attr:data-closed=move || ctx.state.get().is_closed().then_some("")
            attr:data-disabled=ctx.disabled.then_some("")
        >
            {children()}
        </button>
    }
}

#[component]
pub fn ListboxOptions(
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_context::<ListboxContext>();

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        match Key::from_event(&ev) {
            Some(Key::Escape) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Closed);
                // Focus the button
                if let Some(btn) = ctx.button_ref.get() {
                    let _ = btn.focus();
                }
            }
            Some(Key::ArrowDown) => {
                ev.prevent_default();
                ctx.active_option_idx.update(|idx| {
                    *idx = Some(idx.map_or(0, |i| i + 1));
                });
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                ctx.active_option_idx.update(|idx| {
                    *idx = idx.and_then(|i| i.checked_sub(1)).or(Some(0));
                });
            }
            Some(Key::Home) => {
                ev.prevent_default();
                ctx.active_option_idx.set(Some(0));
            }
            Some(Key::End) => {
                ev.prevent_default();
                // Set to last - consumers need to cap this
            }
            _ => {}
        }
    };

    let options_id = ctx.options_id.get_value();
    let button_id = ctx.button_id.get_value();

    move || {
        if ctx.state.get().is_open() {
            Some(view! {
                <div
                    id=options_id.clone()
                    node_ref=ctx.options_ref
                    role="listbox"
                    tabindex="0"
                    aria-labelledby=button_id.clone()
                    on:keydown=handle_keydown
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
pub fn ListboxOption(
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let id = generate_id("listbox-option");

    view! {
        <div
            id=id
            role="option"
            aria-disabled=disabled.to_string()
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
        </div>
    }
}
