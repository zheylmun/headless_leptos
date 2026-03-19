use leptos::prelude::*;
use leptos_headless::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"let last_action = RwSignal::new(String::from("None"));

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
}"#;

#[component]
pub fn MenuDemo() -> impl IntoView {
    let last_action = RwSignal::new(String::from("None"));

    view! {
        <section id="menu" class="component-section">
            <h2>"Menu"</h2>
            <p>"A dropdown menu with keyboard navigation."</p>
            <div class="demo-area">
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
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
