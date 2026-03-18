use leptos::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct RadioGroupContext {
    pub option_count: RwSignal<usize>,
    pub active_idx: RwSignal<usize>,
    pub disabled: bool,
}
