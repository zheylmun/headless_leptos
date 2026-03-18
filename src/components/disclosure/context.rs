use leptos::prelude::*;
use crate::primitives::controllable::Controllable;

#[derive(Clone, Copy)]
pub(crate) struct DisclosureContext {
    pub state: Controllable<bool>,
    pub button_id: StoredValue<String>,
    pub panel_id: StoredValue<String>,
    pub button_ref: NodeRef<leptos::html::Button>,
    pub panel_ref: NodeRef<leptos::html::Div>,
}
