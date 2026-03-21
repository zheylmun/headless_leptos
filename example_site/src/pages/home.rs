use leptos::prelude::*;
use highlight_macro::highlight_rust;

use crate::components::CodeBlock;

const INSTALL_CODE: &str = highlight_rust!(r#"cargo add headless_leptos"#);

const USAGE_CODE: &str = highlight_rust!(r#"use headless_leptos::prelude::*;

view! {
    <Button on:click=move |_| { /* ... */ }>
        "Click me"
    </Button>
}"#);

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="page">
            <img src="/logo.svg" alt="Headless Leptos logo" class="home-logo" />
            <h1>"Headless Leptos"</h1>
            <p class="page-description">
                "Headless, accessible UI components for Leptos 0.8. "
                "Components handle ARIA attributes, keyboard navigation, and state — you control markup and styling."
            </p>

            <div class="home-section">
                <h2>"Install"</h2>
                <CodeBlock code=INSTALL_CODE />
            </div>

            <div class="home-section">
                <h2>"Features"</h2>
                <ul class="feature-list">
                    <li>"16 accessible components — Button, Dialog, Listbox, Combobox, Tabs, and more"</li>
                    <li>"Full keyboard navigation and WAI-ARIA compliance"</li>
                    <li>"Controlled and uncontrolled state patterns"</li>
                    <li>"Data attributes for styling hooks (data-open, data-selected, data-active, ...)"</li>
                    <li>"Per-component feature flags for minimal bundle size"</li>
                    <li>"Zero styling opinions — bring your own CSS"</li>
                </ul>
            </div>

            <div class="home-section">
                <h2>"Usage"</h2>
                <CodeBlock code=USAGE_CODE />
            </div>
        </div>
    }
}
