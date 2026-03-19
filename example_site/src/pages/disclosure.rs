use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"view! {
    <Disclosure>
        <DisclosureButton>"What is headless_leptos?"</DisclosureButton>
        <DisclosurePanel>
            <p>"A collection of unstyled, accessible UI components for Leptos."</p>
        </DisclosurePanel>
    </Disclosure>
}"#);

#[component]
pub fn DisclosurePage() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"Disclosure"</h1>
            <p class="page-description">"Expandable sections for FAQ-style content."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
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
                <div class="mt-sm">
                    <Disclosure default_open=true>
                        <DisclosureButton attr:class="hui-btn">
                            "Is it accessible? (default open)"
                        </DisclosureButton>
                        <DisclosurePanel>
                            <div class="disclosure-panel">
                                "Yes! All components follow WAI-ARIA patterns with proper roles and keyboard navigation."
                            </div>
                        </DisclosurePanel>
                    </Disclosure>
                </div>
            </ExampleCard>
        </div>
    }
}
