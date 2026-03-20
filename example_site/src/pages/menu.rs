use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn MenuPage() -> impl IntoView {
    let last_action = RwSignal::new(String::from("None"));
    let grouped_action = RwSignal::new(String::from("None"));
    let danger_action = RwSignal::new(String::from("None"));

    let (basic_code, basic_demo) = view_and_code!(r#"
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
    "#);

    let (grouped_code, grouped_demo) = view_and_code!(r#"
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
    "#);

    let (danger_code, danger_demo) = view_and_code!(r#"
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
    "#);

    view! {
        <div class="page">
            <h1>"Menu"</h1>
            <p class="page-description">"A dropdown menu with keyboard navigation."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="Grouped Actions" code=grouped_code>
                {grouped_demo}
            </ExampleCard>

            <ExampleCard title="Danger Action" code=danger_code>
                {danger_demo}
            </ExampleCard>
        </div>
    }
}
