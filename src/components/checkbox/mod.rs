use leptos::prelude::*;
use crate::primitives::controllable::Controllable;
use crate::primitives::id::generate_id;
use crate::primitives::keyboard::Key;
use crate::components::label::LabelContext;
use crate::components::description::DescriptionContext;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckboxState {
    Checked,
    Unchecked,
    Indeterminate,
}

impl CheckboxState {
    pub fn is_checked(self) -> bool {
        self == Self::Checked
    }

    pub fn is_indeterminate(self) -> bool {
        self == Self::Indeterminate
    }
}

impl From<bool> for CheckboxState {
    fn from(checked: bool) -> Self {
        if checked { Self::Checked } else { Self::Unchecked }
    }
}

#[component]
pub fn Checkbox(
    #[prop(optional, into)] checked: Option<Signal<bool>>,
    #[prop(optional)] default_checked: bool,
    #[prop(optional)] on_change: Option<Callback<bool>>,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] indeterminate: bool,
    /// When provided, renders a hidden input for native form submission.
    #[prop(optional)] name: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let controllable = Controllable::new(checked, default_checked, on_change);
    let id = generate_id("checkbox");

    let label_ctx = LabelContext::new();
    provide_context(label_ctx.clone());
    let desc_ctx = DescriptionContext::new();
    provide_context(desc_ctx.clone());

    let toggle = move || {
        if !disabled {
            controllable.set(!controllable.get());
        }
    };

    let handle_click = move |_ev: web_sys::MouseEvent| {
        toggle();
    };

    let handle_keydown = move |ev: web_sys::KeyboardEvent| {
        if let Some(Key::Space) = Key::from_event(&ev) {
            ev.prevent_default();
            toggle();
        }
    };

    let labelledby = label_ctx.labelledby();
    let describedby = desc_ctx.describedby();

    let aria_checked = move || {
        if indeterminate { "mixed".to_string() } else { controllable.get().to_string() }
    };

    view! {
        <div
            id=id
            role="checkbox"
            tabindex="0"
            aria-checked=aria_checked
            aria-labelledby=move || labelledby.get()
            aria-describedby=move || describedby.get()
            aria-disabled=disabled.to_string()
            on:click=handle_click
            on:keydown=handle_keydown
            class:checked=move || controllable.get()
            attr:data-disabled=disabled.then_some("")
        >
            {children.map(|c| c())}
            {name.map(|name| view! {
                <input
                    type="hidden"
                    name=name
                    value=move || if controllable.get() { "on" } else { "" }
                />
            })}
        </div>
    }
}
