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

const GROUPED_CODE: &str = highlight_rust!(r#"view! {
    <Menu>
        <MenuButton>"File ▾"</MenuButton>
        <MenuItems>
            <MenuItem on_select=/* ... */>"Edit"</MenuItem>
            <MenuItem on_select=/* ... */>"Duplicate"</MenuItem>
            <div class="menu-separator" />
            <MenuItem on_select=/* ... */>"Archive"</MenuItem>
            <MenuItem on_select=/* ... */>"Move"</MenuItem>
            <div class="menu-separator" />
            <MenuItem disabled=true>"Delete"</MenuItem>
        </MenuItems>
    </Menu>
}"#);

const DANGER_CODE: &str = highlight_rust!(r#"view! {
    <Menu>
        <MenuButton>"Manage ▾"</MenuButton>
        <MenuItems>
            <MenuItem on_select=/* ... */>"Edit"</MenuItem>
            <MenuItem on_select=/* ... */>"Duplicate"</MenuItem>
            <div class="menu-separator" />
            <div class="menu-item-danger">
                <MenuItem on_select=/* ... */>"Delete permanently"</MenuItem>
            </div>
        </MenuItems>
    </Menu>
}"#);

#[component]
pub fn MenuPage() -> impl IntoView {
    let last_action = RwSignal::new(String::from("None"));
    let grouped_action = RwSignal::new(String::from("None"));
    let danger_action = RwSignal::new(String::from("None"));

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

            <ExampleCard title="Grouped Actions" code=GROUPED_CODE>
                <div class="menu-wrapper">
                    <Menu>
                        <MenuButton attr:class="hui-btn">
                            "File ▾"
                        </MenuButton>
                        <MenuItems>
                            <MenuItem on_select=Callback::new(move |_| grouped_action.set("Edit".into()))>
                                "Edit"
                            </MenuItem>
                            <MenuItem on_select=Callback::new(move |_| grouped_action.set("Duplicate".into()))>
                                "Duplicate"
                            </MenuItem>
                            <div class="menu-separator"></div>
                            <MenuItem on_select=Callback::new(move |_| grouped_action.set("Archive".into()))>
                                "Archive"
                            </MenuItem>
                            <MenuItem on_select=Callback::new(move |_| grouped_action.set("Move".into()))>
                                "Move"
                            </MenuItem>
                            <div class="menu-separator"></div>
                            <MenuItem disabled=true>
                                "Delete"
                            </MenuItem>
                        </MenuItems>
                    </Menu>
                </div>
                <p class="status-text mt-sm">
                    "Last action: " {move || grouped_action.get()}
                </p>
            </ExampleCard>

            <ExampleCard title="Danger Action" code=DANGER_CODE>
                <div class="menu-wrapper">
                    <Menu>
                        <MenuButton attr:class="hui-btn">
                            "Manage ▾"
                        </MenuButton>
                        <MenuItems>
                            <MenuItem on_select=Callback::new(move |_| danger_action.set("Edit".into()))>
                                "Edit"
                            </MenuItem>
                            <MenuItem on_select=Callback::new(move |_| danger_action.set("Duplicate".into()))>
                                "Duplicate"
                            </MenuItem>
                            <div class="menu-separator"></div>
                            <div class="menu-item-danger">
                                <MenuItem on_select=Callback::new(move |_| danger_action.set("Delete permanently".into()))>
                                    "Delete permanently"
                                </MenuItem>
                            </div>
                        </MenuItems>
                    </Menu>
                </div>
                <p class="status-text mt-sm">
                    "Last action: " {move || danger_action.get()}
                </p>
            </ExampleCard>
        </div>
    }
}
