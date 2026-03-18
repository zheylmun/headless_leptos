use leptos::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct TabsContext {
    pub active_index: RwSignal<usize>,
    pub on_change: Option<Callback<usize>>,
    pub tab_ids: RwSignal<Vec<String>>,
    pub panel_ids: RwSignal<Vec<String>>,
}
