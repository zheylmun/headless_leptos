mod context;

use leptos::prelude::*;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use context::TabsContext;

#[component]
pub fn Tabs(
    #[prop(optional, into)] selected_index: Option<Signal<usize>>,
    #[prop(optional)] default_index: usize,
    #[prop(optional)] on_change: Option<Callback<usize>>,
    children: Children,
) -> impl IntoView {
    let active_index = RwSignal::new(default_index);

    if let Some(controlled) = selected_index {
        Effect::new(move |_| {
            active_index.set(controlled.get());
        });
    }

    let tab_ids = RwSignal::new(Vec::<String>::new());
    let panel_ids = RwSignal::new(Vec::<String>::new());

    let ctx = TabsContext {
        active_index,
        on_change,
        tab_ids,
        panel_ids,
    };
    provide_context(ctx);

    view! {
        <div>
            {children()}
        </div>
    }
}

#[component]
pub fn TabList(
    children: Children,
) -> impl IntoView {
    view! {
        <div role="tablist">
            {children()}
        </div>
    }
}

#[component]
pub fn Tab(
    #[prop(optional)] index: Option<usize>,
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TabsContext>();
    let id = generate_id("tab");

    // Register tab ID
    let tab_index = {
        let id_clone = id.clone();
        ctx.tab_ids.try_update(|ids| {
            let idx = ids.len();
            ids.push(id_clone);
            idx
        }).unwrap_or(0)
    };

    let my_index = index.unwrap_or(tab_index);

    let is_selected = move || ctx.active_index.get() == my_index;

    let activate = move || {
        if !disabled {
            ctx.active_index.set(my_index);
            if let Some(on_change) = ctx.on_change {
                on_change.run(my_index);
            }
        }
    };

    let handle_click = move |_: web_sys::MouseEvent| {
        activate();
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        match Key::from_event(&ev) {
            Some(Key::ArrowRight) => {
                ev.prevent_default();
                let next = ctx.active_index.get() + 1;
                let count = ctx.tab_ids.get().len();
                if count > 0 {
                    ctx.active_index.set(next % count);
                    if let Some(on_change) = ctx.on_change {
                        on_change.run(next % count);
                    }
                }
            }
            Some(Key::ArrowLeft) => {
                ev.prevent_default();
                let count = ctx.tab_ids.get().len();
                if count > 0 {
                    let prev = ctx.active_index.get().checked_sub(1).unwrap_or(count - 1);
                    ctx.active_index.set(prev);
                    if let Some(on_change) = ctx.on_change {
                        on_change.run(prev);
                    }
                }
            }
            Some(Key::Home) => {
                ev.prevent_default();
                ctx.active_index.set(0);
                if let Some(on_change) = ctx.on_change {
                    on_change.run(0);
                }
            }
            Some(Key::End) => {
                ev.prevent_default();
                let count = ctx.tab_ids.get().len();
                if count > 0 {
                    ctx.active_index.set(count - 1);
                    if let Some(on_change) = ctx.on_change {
                        on_change.run(count - 1);
                    }
                }
            }
            _ => {}
        }
    };

    let panel_ids = ctx.panel_ids;

    view! {
        <button
            id=id
            role="tab"
            type="button"
            tabindex=move || if is_selected() { "0" } else { "-1" }
            aria-selected=move || is_selected().to_string()
            aria-controls=move || panel_ids.get().get(my_index).cloned()
            disabled=disabled
            on:click=handle_click
            on:keydown=handle_keydown
            attr:data-selected=move || is_selected().then_some("")
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
        </button>
    }
}

#[component]
pub fn TabPanels(
    children: Children,
) -> impl IntoView {
    view! {
        <div>
            {children()}
        </div>
    }
}

#[component]
pub fn TabPanel(
    #[prop(optional)] index: Option<usize>,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_context::<TabsContext>();
    let id = generate_id("tab-panel");

    let panel_index = {
        let id_clone = id.clone();
        ctx.panel_ids.try_update(|ids| {
            let idx = ids.len();
            ids.push(id_clone);
            idx
        }).unwrap_or(0)
    };

    let my_index = index.unwrap_or(panel_index);

    let is_selected = move || ctx.active_index.get() == my_index;

    let tab_ids = ctx.tab_ids;
    let id_clone = id.clone();

    move || {
        if is_selected() {
            let id_view = id_clone.clone();
            Some(view! {
                <div
                    id=id_view
                    role="tabpanel"
                    tabindex="0"
                    aria-labelledby=move || tab_ids.get().get(my_index).cloned()
                    attr:data-selected=""
                >
                    {children()}
                </div>
            })
        } else {
            None
        }
    }
}
