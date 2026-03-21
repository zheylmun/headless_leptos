use leptos::prelude::*;
use crate::primitives::controllable::Controllable;

#[derive(Clone, Copy)]
pub(crate) struct RadioGroupContext {
    pub option_count: RwSignal<usize>,
    pub active_idx: RwSignal<usize>,
    pub disabled: Signal<bool>,
    pub on_confirm: Callback<()>,
}

#[derive(Clone, Copy)]
pub(crate) struct RadioGroupSelectionContext<T: Send + Sync + 'static> {
    pub selection: Controllable<Option<T>>,
    pub registered_values: RwSignal<Vec<T>>,
    pub form_values: RwSignal<Vec<String>>,
}
