use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"view! {
    <Disclosure>
        <DisclosureButton>"What is headless_leptos?"</DisclosureButton>
        <DisclosurePanel>
            <p>"A collection of unstyled, accessible UI components for Leptos."</p>
        </DisclosurePanel>
    </Disclosure>
}"#;

#[component]
pub fn DisclosureDemo() -> impl IntoView {
    view! {
        <section id="disclosure" class="component-section">
            <h2>"Disclosure"</h2>
            <p>"Expandable sections for FAQ-style content."</p>
            <div class="demo-area">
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
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
