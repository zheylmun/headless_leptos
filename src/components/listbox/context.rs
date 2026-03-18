use leptos::prelude::*;
use crate::primitives::open_closed::OpenClosedState;

#[derive(Clone, Copy)]
pub(crate) struct ListboxContext {
    pub state: RwSignal<OpenClosedState>,
    pub button_id: StoredValue<String>,
    pub options_id: StoredValue<String>,
    pub button_ref: NodeRef<leptos::html::Button>,
    pub options_ref: NodeRef<leptos::html::Div>,
    pub active_option_idx: RwSignal<Option<usize>>,
    pub disabled: bool,
}
