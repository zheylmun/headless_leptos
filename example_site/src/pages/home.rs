use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"Headless Leptos"</h1>
            <p class="page-description">
                "Headless, accessible UI components for Leptos 0.8. "
                "Components handle ARIA attributes, keyboard navigation, and state — you control markup and styling."
            </p>

            <div class="home-section">
                <h2>"Install"</h2>
                <div class="code-block">
                    <pre>"cargo add headless_leptos"</pre>
                </div>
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
                <div class="code-block">
                    <pre>"use headless_leptos::prelude::*;\n\nview! {\n    <Button on:click=move |_| { /* ... */ }>\n        \"Click me\"\n    </Button>\n}"</pre>
                </div>
            </div>
        </div>
    }
}
