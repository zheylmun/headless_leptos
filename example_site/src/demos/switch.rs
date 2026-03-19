use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"let enabled = RwSignal::new(false);
let enabled_signal: Signal<bool> = enabled.into();

view! {
    <Switch checked=enabled_signal
            on_change=Callback::new(move |v| enabled.set(v)) />
    <span>{move || if enabled.get() { "On" } else { "Off" }}</span>
}"#;

#[component]
pub fn SwitchDemo() -> impl IntoView {
    let enabled = RwSignal::new(false);
    let enabled_signal: Signal<bool> = enabled.into();

    view! {
        <section id="switch" class="component-section">
            <h2>"Switch"</h2>
            <p>"A toggle switch with label."</p>
            <div class="demo-area">
                <div class="demo-row">
                    <Switch
                        checked=enabled_signal
                        on_change=Callback::new(move |v| enabled.set(v))
                    />
                    <span>"Notifications"</span>
                    <span class="status-text">
                        {move || if enabled.get() { "On" } else { "Off" }}
                    </span>
                </div>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
