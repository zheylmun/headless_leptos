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

const DEFAULT_OPEN_CODE: &str = highlight_rust!(r#"view! {
    <Disclosure default_open=true>
        <DisclosureButton>"Is it accessible?"</DisclosureButton>
        <DisclosurePanel>
            <p>"Yes! All components follow WAI-ARIA patterns."</p>
        </DisclosurePanel>
    </Disclosure>
}"#);

const CONTROLLED_CODE: &str = highlight_rust!(r#"let open = RwSignal::new(false);
let open_signal: Signal<bool> = open.into();

view! {
    <button on:click=move |_| open.update(|v| *v = !*v)>
        {move || if open.get() { "Close" } else { "Open" }}
    </button>
    <Disclosure open=open_signal
                on_change=Callback::new(move |v| open.set(v))>
        <DisclosureButton>"Toggle"</DisclosureButton>
        <DisclosurePanel>
            <p>"Controlled from outside."</p>
        </DisclosurePanel>
    </Disclosure>
}"#);

#[component]
pub fn DisclosurePage() -> impl IntoView {
    let controlled_open = RwSignal::new(false);
    let controlled_open_signal: Signal<bool> = controlled_open.into();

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
            </ExampleCard>

            <ExampleCard title="Default Open" code=DEFAULT_OPEN_CODE>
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
            </ExampleCard>

            <ExampleCard title="Controlled" code=CONTROLLED_CODE>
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
            </ExampleCard>
        </div>
    }
}
