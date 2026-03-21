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
    pub disabled_items: RwSignal<Vec<bool>>,
    pub item_labels: RwSignal<Vec<String>>,
}

impl MenuContext {
    pub fn activate_item(&self, idx: usize) {
        let is_disabled = self
            .disabled_items
            .with(|d| d.get(idx).copied().unwrap_or(false));
        if is_disabled {
            return;
        }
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

    /// Returns the next enabled item index in the given direction, or None.
    pub fn next_enabled(&self, from: Option<usize>, forward: bool) -> Option<usize> {
        let count = self.item_count.get();
        if count == 0 {
            return None;
        }
        self.disabled_items.with(|disabled| {
            let start = match from {
                Some(i) => {
                    if forward {
                        (i + 1) % count
                    } else if i > 0 {
                        i - 1
                    } else {
                        count - 1
                    }
                }
                None => {
                    if forward {
                        0
                    } else {
                        count - 1
                    }
                }
            };
            for offset in 0..count {
                let idx = if forward {
                    (start + offset) % count
                } else {
                    (start + count - offset) % count
                };
                if !disabled.get(idx).copied().unwrap_or(false) {
                    return Some(idx);
                }
            }
            None
        })
    }

    pub fn first_enabled(&self) -> Option<usize> {
        self.disabled_items.with(|disabled| {
            (0..self.item_count.get()).find(|&i| !disabled.get(i).copied().unwrap_or(false))
        })
    }

    pub fn last_enabled(&self) -> Option<usize> {
        self.disabled_items.with(|disabled| {
            (0..self.item_count.get())
                .rev()
                .find(|&i| !disabled.get(i).copied().unwrap_or(false))
        })
    }

    /// Returns the index of the first enabled item whose label starts with `query`.
    pub fn find_by_prefix(&self, query: &str) -> Option<usize> {
        let query = query.to_lowercase();
        self.item_labels.with(|labels| {
            self.disabled_items.with(|disabled| {
                labels
                    .iter()
                    .enumerate()
                    .find(|(i, label)| {
                        !disabled.get(*i).copied().unwrap_or(false)
                            && label.to_lowercase().starts_with(&query)
                    })
                    .map(|(i, _)| i)
            })
        })
    }
}
