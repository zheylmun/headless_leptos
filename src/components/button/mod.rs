use leptos::prelude::*;
use crate::primitives::id::generate_id;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonType {
    #[default]
    Button,
    Submit,
    Reset,
}

impl ButtonType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Submit => "submit",
            Self::Reset => "reset",
        }
    }
}

#[component]
pub fn Button(
    #[prop(optional)] id: Option<String>,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] r#type: ButtonType,
    children: Children,
) -> impl IntoView {
    let id = id.unwrap_or_else(|| generate_id("button"));

    view! {
        <button
            id=id
            type=r#type.as_str()
            disabled=disabled
            attr:data-disabled=disabled.then_some("")
        >
            {children()}
        </button>
    }
}
