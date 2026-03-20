use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn SwitchPage() -> impl IntoView {
    let enabled = RwSignal::new(false);
    let enabled_signal: Signal<bool> = enabled.into();

    let label_enabled = RwSignal::new(false);
    let label_enabled_signal: Signal<bool> = label_enabled.into();

    let (basic_code, basic_demo) = view_and_code!(r#"
        <div class="demo-row">
            <Switch
                checked=enabled_signal
                on_change=Callback::new(move |v| enabled.set(v))
            />
            <span class="status-text">
                {move || if enabled.get() { "On" } else { "Off" }}
            </span>
        </div>
    "#);

    let (label_code, label_demo) = view_and_code!(r#"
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
    "#);

    let (disabled_code, disabled_demo) = view_and_code!(r#"
        <div class="demo-row mb-sm">
            <Switch disabled=true />
            <span>"Disabled off"</span>
        </div>
        <div class="demo-row">
            <Switch default_checked=true disabled=true />
            <span>"Disabled on"</span>
        </div>
    "#);

    view! {
        <div class="page">
            <h1>"Switch"</h1>
            <p class="page-description">"A toggle switch with label."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="With Label & Description" code=label_code>
                {label_demo}
            </ExampleCard>

            <ExampleCard title="Disabled" code=disabled_code>
                {disabled_demo}
            </ExampleCard>
        </div>
    }
}
