use leptos::prelude::*;
use crate::primitives::controllable::Controllable;
use crate::primitives::open_closed::OpenClosedState;

#[derive(Clone, Copy)]
pub(crate) struct ListboxContext {
    pub state: RwSignal<OpenClosedState>,
    pub button_id: StoredValue<String>,
    pub options_id: StoredValue<String>,
    pub button_ref: NodeRef<leptos::html::Button>,
    pub options_ref: NodeRef<leptos::html::Div>,
    pub active_option_idx: RwSignal<Option<usize>>,
    pub option_count: RwSignal<usize>,
    pub disabled: Signal<bool>,
    pub on_confirm: Callback<()>,
}

#[derive(Clone, Copy)]
pub(crate) struct ListboxSelectionContext<T: Send + Sync + 'static> {
    pub selection: Controllable<Option<T>>,
    pub registered_values: RwSignal<Vec<T>>,
    pub form_values: RwSignal<Vec<String>>,
}
