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
use context::{ListboxContext, ListboxSelectionContext};

#[component]
pub fn Listbox<T: Clone + PartialEq + Send + Sync + 'static>(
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
    let button_id = StoredValue::new(generate_id("listbox-button"));
    let options_id = StoredValue::new(generate_id("listbox-options"));
    let button_ref = NodeRef::<leptos::html::Button>::new();
    let options_ref = NodeRef::<leptos::html::Div>::new();
    let active_option_idx = RwSignal::new(Option::<usize>::None);
    let option_count = RwSignal::new(0usize);

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());

    let selection = Controllable::new(value, default_value, on_change);
    let registered_values: RwSignal<Vec<T>> = RwSignal::new(Vec::new());
    let form_values: RwSignal<Vec<String>> = RwSignal::new(Vec::new());

    let on_confirm = Callback::new(move |(): ()| {
        if let Some(idx) = active_option_idx.get() {
            registered_values.with(|vals| {
                if let Some(val) = vals.get(idx) {
                    selection.set(Some(val.clone()));
                }
            });
            state.set(OpenClosedState::Closed);
            active_option_idx.set(None);
            if let Some(btn) = button_ref.get() {
                let _ = btn.focus();
            }
        }
    });

    let ctx = ListboxContext {
        state,
        button_id,
        options_id,
        button_ref,
        options_ref,
        active_option_idx,
        option_count,
        disabled,
        on_confirm,
    };
    provide_context(ctx);

    let sel_ctx = ListboxSelectionContext {
        selection,
        registered_values,
        form_values,
    };
    provide_context(sel_ctx);

    let container_ref = NodeRef::<leptos::html::Div>::new();

    // Close listbox on click outside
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
pub fn ListboxButton(
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<ListboxContext>("ListboxButton", "Listbox");

    let toggle = move |_: web_sys::MouseEvent| {
        if !ctx.disabled.get() {
            ctx.state.update(|s| *s = s.toggle());
        }
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if ctx.disabled.get() {
            return;
        }
        let is_open = ctx.state.get().is_open();
        match Key::from_event(&ev) {
            Some(Key::Enter | Key::Space) if !is_open => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Open);
                ctx.active_option_idx.set(Some(0));
            }
            Some(Key::Enter | Key::Space) if is_open => {
                ev.prevent_default();
                ctx.on_confirm.run(());
            }
            Some(Key::ArrowDown) => {
                ev.prevent_default();
                if !is_open {
                    ctx.state.set(OpenClosedState::Open);
                }
                let count = ctx.option_count.get();
                if count > 0 {
                    ctx.active_option_idx.update(|idx| {
                        *idx = Some(idx.map_or(0, |i| (i + 1) % count));
                    });
                }
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
                if !is_open {
                    ctx.state.set(OpenClosedState::Open);
                }
                let count = ctx.option_count.get();
                if count > 0 {
                    ctx.active_option_idx.update(|idx| {
                        *idx = Some(match *idx {
                            Some(i) if i > 0 => i - 1,
                            _ => count - 1,
                        });
                    });
                }
            }
            Some(Key::Home) if is_open => {
                ev.prevent_default();
                ctx.active_option_idx.set(Some(0));
            }
            Some(Key::End) if is_open => {
                ev.prevent_default();
                let count = ctx.option_count.get();
                if count > 0 {
                    ctx.active_option_idx.set(Some(count - 1));
                }
            }
            Some(Key::Escape) if is_open => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Closed);
                ctx.active_option_idx.set(None);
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
            disabled=move || ctx.disabled.get()
            on:click=toggle
            on:keydown=handle_keydown
            attr:data-open=move || ctx.state.get().is_open().then_some("")
            attr:data-closed=move || ctx.state.get().is_closed().then_some("")
            attr:data-disabled=move || ctx.disabled.get().then_some("")
        >
            {children()}
        </button>
    }
}

#[component]
pub fn ListboxOptions(
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_component_context::<ListboxContext>("ListboxOptions", "Listbox");

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        let count = ctx.option_count.get();
        match Key::from_event(&ev) {
            Some(Key::Escape) => {
                ev.prevent_default();
                ctx.state.set(OpenClosedState::Closed);
                if let Some(btn) = ctx.button_ref.get() {
                    let _ = btn.focus();
                }
            }
            Some(Key::Enter | Key::Space) => {
                ev.prevent_default();
                ctx.on_confirm.run(());
            }
            Some(Key::ArrowDown) => {
                ev.prevent_default();
                ctx.active_option_idx.update(|idx| {
                    *idx = Some(match *idx {
                        Some(i) if count > 0 => (i + 1) % count,
                        _ => 0,
                    });
                });
            }
            Some(Key::ArrowUp) => {
                ev.prevent_default();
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
            Some(Key::End) => {
                ev.prevent_default();
                if count > 0 {
                    ctx.active_option_idx.set(Some(count - 1));
                }
            }
            _ => {}
        }
    };

    let options_id = ctx.options_id.get_value();
    let button_id = ctx.button_id.get_value();

    move || {
        if ctx.state.get().is_open() {
            ctx.options_ref.on_load(move |el| {
                let _ = el.focus();
            });
            Some(view! {
                <div
                    id=options_id.clone()
                    node_ref=ctx.options_ref
                    role="listbox"
                    tabindex="0"
                    aria-labelledby=button_id.clone()
                    on:keydown=handle_keydown
                    attr:data-open=""
                    style:outline="none"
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
pub fn ListboxOption<T: Clone + PartialEq + Send + Sync + 'static>(
    value: T,
    #[prop(optional)] disabled: bool,
    /// String value submitted in forms when this option is selected.
    #[prop(optional)] form_value: Option<String>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<ListboxContext>("ListboxOption", "Listbox");
    let sel_ctx = expect_component_context::<ListboxSelectionContext<T>>("ListboxOption", "Listbox");
    let id = generate_id("listbox-option");

    let my_index = {
        let value_clone = value.clone();
        let idx = sel_ctx.registered_values.try_update(|vals| {
            let idx = vals.len();
            vals.push(value_clone);
            idx
        }).unwrap_or(0);
        ctx.option_count.update(|c| *c += 1);
        sel_ctx
            .form_values
            .update(|fv| fv.push(form_value.unwrap_or_default()));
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
