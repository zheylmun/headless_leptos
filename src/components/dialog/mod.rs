mod context;

use leptos::prelude::*;
use leptos::portal::Portal;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::primitives::open_closed::OpenClosedState;
use crate::components::label::LabelContext;
use crate::components::description::DescriptionContext;
use crate::primitives::context::expect_component_context;
use context::DialogContext;

#[component]
pub fn Dialog(
    #[prop(into)] open: Signal<bool>,
    on_close: Callback<bool>,
    #[prop(optional)] id: Option<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let id = StoredValue::new(id.unwrap_or_else(|| generate_id("dialog")));
    let state = RwSignal::new(OpenClosedState::from(open.get_untracked()));

    Effect::new(move |_| {
        state.set(OpenClosedState::from(open.get()));
    });

    let panel_id = StoredValue::new(generate_id("dialog-panel"));
    let title_id = StoredValue::new(generate_id("dialog-title"));
    let panel_ref = NodeRef::<leptos::html::Div>::new();

    let label_ctx = LabelContext::new();
    let desc_ctx = DescriptionContext::new();
    provide_context(label_ctx.clone());
    provide_context(desc_ctx.clone());

    let ctx = DialogContext {
        state,
        panel_id,
        title_id,
        panel_ref,
        on_close,
    };
    provide_context(ctx);

    let close = move || {
        on_close.run(false);
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if let Some(Key::Escape) = Key::from_event(&ev) {
            ev.prevent_default();
            ev.stop_propagation();
            close();
        }
    };

    let describedby = desc_ctx.describedby();

    let dialog_ref = NodeRef::<leptos::html::Div>::new();

    move || {
        if state.get().is_open() {
            dialog_ref.on_load(move |el| {
                let _ = el.focus();
            });
            let children = children.clone();
            Some(view! {
                <Portal>
                    <div
                        id=id.get_value()
                        node_ref=dialog_ref
                        role="dialog"
                        tabindex="-1"
                        aria-modal="true"
                        aria-labelledby=title_id.get_value()
                        aria-describedby=move || describedby.get()
                        on:keydown=handle_keydown
                        attr:data-open=""
                        style:outline="none"
                    >
                        {children()}
                    </div>
                </Portal>
            })
        } else {
            None
        }
    }
}

#[component]
pub fn DialogPanel(
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<DialogContext>("DialogPanel", "Dialog");
    let panel_id = ctx.panel_id.get_value();

    view! {
        <div
            id=panel_id
            node_ref=ctx.panel_ref
            attr:data-open=""
        >
            {children()}
        </div>
    }
}

#[component]
pub fn DialogTitle(
    #[prop(optional)] id: Option<String>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_component_context::<DialogContext>("DialogTitle", "Dialog");
    let id = id.unwrap_or_else(|| ctx.title_id.get_value());

    view! {
        <h2 id=id>
            {children()}
        </h2>
    }
}

#[component]
pub fn DialogBackdrop(
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_component_context::<DialogContext>("DialogBackdrop", "Dialog");

    let handle_click = move |_: web_sys::MouseEvent| {
        ctx.on_close.run(false);
    };

    view! {
        <div
            aria-hidden="true"
            on:click=handle_click
            attr:data-open=move || ctx.state.get().is_open().then_some("")
            attr:data-closed=move || ctx.state.get().is_closed().then_some("")
        >
            {children.map(|c| c())}
        </div>
    }
}
