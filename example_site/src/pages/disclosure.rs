use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn DisclosurePage() -> impl IntoView {
    let controlled_open = RwSignal::new(false);
    let controlled_open_signal: Signal<bool> = controlled_open.into();

    let (basic_code, basic_demo) = view_and_code!(r#"
        <Disclosure>
            <DisclosureButton attr:class="hui-btn">
                "What is headless_leptos?"
            </DisclosureButton>
            <DisclosurePanel>
                <div class="disclosure-panel">
                    "A collection of unstyled, accessible UI components for Leptos."
                </div>
            </DisclosurePanel>
        </Disclosure>
    "#);

    let (default_open_code, default_open_demo) = view_and_code!(r#"
        <Disclosure default_open=true>
            <DisclosureButton attr:class="hui-btn">
                "Is it accessible?"
            </DisclosureButton>
            <DisclosurePanel>
                <div class="disclosure-panel">
                    "Yes! All components follow WAI-ARIA patterns with proper roles and keyboard navigation."
                </div>
            </DisclosurePanel>
        </Disclosure>
    "#);

    let (controlled_code, controlled_demo) = view_and_code!(r#"
        <div class="mb-sm">
            <button
                class="hui-btn"
                on:click=move |_| controlled_open.update(|v| *v = !*v)
            >
                {move || if controlled_open.get() { "Close externally" } else { "Open externally" }}
            </button>
        </div>
        <Disclosure
            open=controlled_open_signal
            on_change=Callback::new(move |v| controlled_open.set(v))
        >
            <DisclosureButton attr:class="hui-btn">
                "Toggle"
            </DisclosureButton>
            <DisclosurePanel>
                <div class="disclosure-panel">
                    "This disclosure is controlled from outside — the external button and the disclosure button both work."
                </div>
            </DisclosurePanel>
        </Disclosure>
        <p class="status-text mt-sm">
            "Open: " {move || controlled_open.get().to_string()}
        </p>
    "#);

    view! {
        <div class="page">
            <h1>"Disclosure"</h1>
            <p class="page-description">"Expandable sections for FAQ-style content."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="Default Open" code=default_open_code>
                {default_open_demo}
            </ExampleCard>

            <ExampleCard title="Controlled" code=controlled_code>
                {controlled_demo}
            </ExampleCard>
        </div>
    }
}
