use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let enabled = RwSignal::new(false);
let enabled_signal: Signal<bool> = enabled.into();

view! {
    <Switch checked=enabled_signal
            on_change=Callback::new(move |v| enabled.set(v)) />
    <span>{move || if enabled.get() { "On" } else { "Off" }}</span>
}"#);

#[component]
pub fn SwitchPage() -> impl IntoView {
    let enabled = RwSignal::new(false);
    let enabled_signal: Signal<bool> = enabled.into();

    view! {
        <div class="page">
            <h1>"Switch"</h1>
            <p class="page-description">"A toggle switch with label."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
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
            </ExampleCard>
        </div>
    }
}
