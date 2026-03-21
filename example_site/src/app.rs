use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;

use crate::layout::Layout;
use crate::pages::*;

fn base_path() -> String {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector("base[href]").ok()?)
        .and_then(|el| el.get_attribute("href"))
        .map(|href| href.trim_end_matches('/').to_string())
        .unwrap_or_default()
}

#[component]
pub fn App() -> impl IntoView {
    let base = base_path();
    view! {
        <Router base=base>
            <Routes fallback=|| view! { <p>"Page not found"</p> }>
                <ParentRoute path=path!("") view=Layout>
                    <Route path=path!("") view=HomePage />
                    <Route path=path!("button") view=ButtonPage />
                    <Route path=path!("switch") view=SwitchPage />
                    <Route path=path!("checkbox") view=CheckboxPage />
                    <Route path=path!("disclosure") view=DisclosurePage />
                    <Route path=path!("dialog") view=DialogPage />
                    <Route path=path!("popover") view=PopoverPage />
                    <Route path=path!("menu") view=MenuPage />
                    <Route path=path!("tabs") view=TabsPage />
                    <Route path=path!("listbox") view=ListboxPage />
                    <Route path=path!("combobox") view=ComboboxPage />
                    <Route path=path!("radio-group") view=RadioGroupPage />
                    <Route path=path!("select") view=SelectPage />
                    <Route path=path!("field") view=FieldPage />
                    <Route path=path!("label") view=LabelPage />
                    <Route path=path!("description") view=DescriptionPage />
                    <Route path=path!("transition") view=TransitionPage />
                </ParentRoute>
            </Routes>
        </Router>
    }
}
