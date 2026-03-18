use leptos::prelude::*;
use crate::primitives::controllable::Controllable;

#[derive(Clone, Copy)]
pub(crate) struct TabsContext {
    pub active_index: Controllable<usize>,
    pub tab_ids: RwSignal<Vec<String>>,
    pub panel_ids: RwSignal<Vec<String>>,
}
