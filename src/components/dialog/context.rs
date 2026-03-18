use leptos::prelude::*;
use crate::primitives::open_closed::OpenClosedState;

#[derive(Clone, Copy)]
pub(crate) struct DialogContext {
    pub state: RwSignal<OpenClosedState>,
    pub panel_id: StoredValue<String>,
    pub title_id: StoredValue<String>,
    pub panel_ref: NodeRef<leptos::html::Div>,
    pub on_close: Callback<bool>,
}
