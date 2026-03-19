use leptos::prelude::*;
use crate::primitives::open_closed::OpenClosedState;

#[derive(Clone, Copy)]
pub(crate) struct MenuContext {
    pub state: RwSignal<OpenClosedState>,
    pub button_id: StoredValue<String>,
    pub items_id: StoredValue<String>,
    pub button_ref: NodeRef<leptos::html::Button>,
    pub items_ref: NodeRef<leptos::html::Div>,
    pub active_item_idx: RwSignal<Option<usize>>,
    pub item_count: RwSignal<usize>,
}
