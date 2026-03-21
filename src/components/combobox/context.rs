use leptos::prelude::*;
use crate::primitives::controllable::Controllable;
use crate::primitives::open_closed::OpenClosedState;

#[derive(Clone, Copy)]
pub(crate) struct ComboboxContext {
    pub state: RwSignal<OpenClosedState>,
    pub input_id: StoredValue<String>,
    pub button_id: StoredValue<String>,
    pub options_id: StoredValue<String>,
    pub input_ref: NodeRef<leptos::html::Input>,
    pub options_ref: NodeRef<leptos::html::Div>,
    pub active_option_idx: RwSignal<Option<usize>>,
    pub option_count: RwSignal<usize>,
    pub option_labels: RwSignal<Vec<String>>,
    pub disabled_options: RwSignal<Vec<bool>>,
    pub visible_indices: Memo<Vec<usize>>,
    pub query: RwSignal<String>,
    pub disabled: Signal<bool>,
    pub on_confirm: Callback<()>,
}

#[derive(Clone, Copy)]
pub(crate) struct ComboboxSelectionContext<T: Send + Sync + 'static> {
    pub selection: Controllable<Option<T>>,
    pub registered_values: RwSignal<Vec<T>>,
    pub form_values: RwSignal<Vec<String>>,
}
