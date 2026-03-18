use leptos::prelude::*;
use crate::primitives::id::generate_id;

#[derive(Clone)]
pub struct LabelContext {
    ids: RwSignal<Vec<String>>,
    target_ref: StoredValue<Option<web_sys::HtmlElement>>,
}

impl LabelContext {
    pub fn new() -> Self {
        Self {
            ids: RwSignal::new(Vec::new()),
            target_ref: StoredValue::new(None),
        }
    }

    pub fn set_target(&self, el: web_sys::HtmlElement) {
        self.target_ref.set_value(Some(el));
    }

    pub fn register(&self, id: String) {
        self.ids.update(|ids| ids.push(id));
    }

    pub fn unregister(&self, id: &str) {
        self.ids.update(|ids| ids.retain(|i| i != id));
    }

    pub fn labelledby(&self) -> Signal<Option<String>> {
        let ids = self.ids;
        Signal::derive(move || {
            let ids = ids.get();
            if ids.is_empty() { None } else { Some(ids.join(" ")) }
        })
    }
}

impl Default for LabelContext {
    fn default() -> Self {
        Self::new()
    }
}

#[component]
pub fn Label(
    #[prop(optional)] id: Option<String>,
    #[prop(optional)] r#for: Option<String>,
    children: Children,
) -> impl IntoView {
    let ctx = use_context::<LabelContext>();
    let id = id.unwrap_or_else(|| generate_id("label"));

    if let Some(ctx) = &ctx {
        ctx.register(id.clone());
        let ctx_clone = ctx.clone();
        let id_clone = id.clone();
        on_cleanup(move || ctx_clone.unregister(&id_clone));
    }

    let handle_click = {
        let ctx = ctx.clone();
        move |ev: web_sys::MouseEvent| {
            if let Some(ctx) = &ctx {
                ctx.target_ref.with_value(|target| {
                    if let Some(el) = target
                        && !is_interactive_element(ev.target().as_ref())
                    {
                        ev.prevent_default();
                        let _ = el.focus();
                    }
                });
            }
        }
    };

    let id_attr = id.clone();
    let for_attr = r#for.clone();
    view! {
        <label id=id_attr for=for_attr on:click=handle_click>
            {children()}
        </label>
    }
}

fn is_interactive_element(target: Option<&web_sys::EventTarget>) -> bool {
    use wasm_bindgen::JsCast;
    let Some(target) = target else { return false };
    let Some(el) = target.dyn_ref::<web_sys::Element>() else { return false };
    let tag = el.tag_name().to_uppercase();
    matches!(tag.as_str(), "A" | "BUTTON" | "INPUT" | "SELECT" | "TEXTAREA")
}
