use leptos::prelude::*;
use crate::primitives::open_closed::OpenClosedState;

#[derive(Clone, Copy)]
pub(crate) struct DisclosureContext {
    pub state: RwSignal<OpenClosedState>,
    pub button_id: StoredValue<String>,
    pub panel_id: StoredValue<String>,
    pub button_ref: NodeRef<leptos::html::Button>,
    pub panel_ref: NodeRef<leptos::html::Div>,
}
