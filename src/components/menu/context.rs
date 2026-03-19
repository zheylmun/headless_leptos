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
    pub item_callbacks: StoredValue<Vec<Option<Callback<()>>>>,
}

impl MenuContext {
    pub fn activate_item(&self, idx: usize) {
        self.item_callbacks.with_value(|cbs| {
            if let Some(Some(cb)) = cbs.get(idx) {
                cb.run(());
            }
        });
        self.state.set(OpenClosedState::Closed);
        self.active_item_idx.set(None);
        if let Some(btn) = self.button_ref.get() {
            let _ = btn.focus();
        }
    }
}
