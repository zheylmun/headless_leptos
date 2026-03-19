use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let last_action = RwSignal::new(String::from("None"));

view! {
    <Menu>
        <MenuButton>"Actions"</MenuButton>
        <MenuItems>
            <MenuItem on_select=Callback::new(move |_| last_action.set("Edit".into()))>
                "Edit"
            </MenuItem>
            <MenuItem on_select=Callback::new(move |_| last_action.set("Duplicate".into()))>
                "Duplicate"
            </MenuItem>
            <MenuItem disabled=true>"Delete"</MenuItem>
        </MenuItems>
    </Menu>
    <p>"Last action: " {move || last_action.get()}</p>
}"#);

#[component]
pub fn MenuPage() -> impl IntoView {
    let last_action = RwSignal::new(String::from("None"));

    view! {
        <div class="page">
            <h1>"Menu"</h1>
            <p class="page-description">"A dropdown menu with keyboard navigation."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
                <div class="menu-wrapper">
                    <Menu>
                        <MenuButton attr:class="hui-btn">
                            "Actions ▾"
                        </MenuButton>
                        <MenuItems>
                            <MenuItem on_select=Callback::new(move |_| last_action.set("Edit".into()))>
                                "Edit"
                            </MenuItem>
                            <MenuItem on_select=Callback::new(move |_| last_action.set("Duplicate".into()))>
                                "Duplicate"
                            </MenuItem>
                            <MenuItem on_select=Callback::new(move |_| last_action.set("Archive".into()))>
                                "Archive"
                            </MenuItem>
                            <MenuItem disabled=true>
                                "Delete (disabled)"
                            </MenuItem>
                        </MenuItems>
                    </Menu>
                </div>
                <p class="status-text mt-sm">
                    "Last action: " {move || last_action.get()}
                </p>
            </ExampleCard>
        </div>
    }
}
