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

const LABEL_CODE: &str = highlight_rust!(r#"let enabled = RwSignal::new(false);
let enabled_signal: Signal<bool> = enabled.into();

view! {
    <div class="switch-field">
        <Switch checked=enabled_signal
                on_change=Callback::new(move |v| enabled.set(v)) />
        <div>
            <Label>"Enable notifications"</Label>
            <Description>"Get notified when someone mentions you."</Description>
        </div>
    </div>
}"#);

const DISABLED_CODE: &str = highlight_rust!(r#"view! {
    <div class="demo-row">
        <Switch disabled=true />
        <span>"Disabled off"</span>
    </div>
    <div class="demo-row">
        <Switch default_checked=true disabled=true />
        <span>"Disabled on"</span>
    </div>
}"#);

#[component]
pub fn SwitchPage() -> impl IntoView {
    let enabled = RwSignal::new(false);
    let enabled_signal: Signal<bool> = enabled.into();

    let label_enabled = RwSignal::new(false);
    let label_enabled_signal: Signal<bool> = label_enabled.into();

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
                    <span class="status-text">
                        {move || if enabled.get() { "On" } else { "Off" }}
                    </span>
                </div>
            </ExampleCard>

            <ExampleCard title="With Label & Description" code=LABEL_CODE>
                <div class="switch-field">
                    <Switch
                        checked=label_enabled_signal
                        on_change=Callback::new(move |v| label_enabled.set(v))
                    />
                    <div>
                        <Label>"Enable notifications"</Label>
                        <Description>"Get notified when someone mentions you."</Description>
                    </div>
                </div>
                <p class="status-text mt-sm">
                    {move || if label_enabled.get() { "Enabled" } else { "Disabled" }}
                </p>
            </ExampleCard>

            <ExampleCard title="Disabled" code=DISABLED_CODE>
                <div class="demo-row mb-sm">
                    <Switch disabled=true />
                    <span>"Disabled off"</span>
                </div>
                <div class="demo-row">
                    <Switch default_checked=true disabled=true />
                    <span>"Disabled on"</span>
                </div>
            </ExampleCard>
        </div>
    }
}
