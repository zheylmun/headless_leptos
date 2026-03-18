use leptos::prelude::*;
use crate::primitives::id::generate_id;

#[derive(Clone)]
pub struct DescriptionContext {
    ids: RwSignal<Vec<String>>,
}

impl DescriptionContext {
    pub fn new() -> Self {
        Self {
            ids: RwSignal::new(Vec::new()),
        }
    }

    pub fn register(&self, id: String) {
        self.ids.update(|ids| ids.push(id));
    }

    pub fn unregister(&self, id: &str) {
        self.ids.update(|ids| ids.retain(|i| i != id));
    }

    pub fn describedby(&self) -> Signal<Option<String>> {
        let ids = self.ids;
        Signal::derive(move || {
            let ids = ids.get();
            if ids.is_empty() { None } else { Some(ids.join(" ")) }
        })
    }
}

impl Default for DescriptionContext {
    fn default() -> Self {
        Self::new()
    }
}

#[component]
pub fn Description(
    #[prop(optional)] id: Option<String>,
    children: Children,
) -> impl IntoView {
    let ctx = use_context::<DescriptionContext>();
    let id = id.unwrap_or_else(|| generate_id("description"));

    if let Some(ctx) = &ctx {
        ctx.register(id.clone());
        let ctx_clone = ctx.clone();
        let id_clone = id.clone();
        on_cleanup(move || ctx_clone.unregister(&id_clone));
    }

    view! {
        <p id=id>
            {children()}
        </p>
    }
}
