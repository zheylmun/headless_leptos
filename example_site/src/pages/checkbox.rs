use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let checked = RwSignal::new(false);
let checked_signal: Signal<bool> = checked.into();

view! {
    <Checkbox checked=checked_signal
              on_change=Callback::new(move |v| checked.set(v)) />
    <p>"Checked: " {move || checked.get().to_string()}</p>
}"#);

const LABEL_CODE: &str = highlight_rust!(r#"let checked = RwSignal::new(false);
let checked_signal: Signal<bool> = checked.into();

view! {
    <Checkbox checked=checked_signal
              on_change=Callback::new(move |v| checked.set(v))>
        <Label>"Subscribe to newsletter"</Label>
        <Description>"We'll send you updates about new features."</Description>
    </Checkbox>
}"#);

const DISABLED_CODE: &str = highlight_rust!(r#"view! {
    <div class="demo-row">
        <Checkbox disabled=true />
        <span>"Disabled unchecked"</span>
    </div>
    <div class="demo-row">
        <Checkbox default_checked=true disabled=true />
        <span>"Disabled checked"</span>
    </div>
}"#);

const INDETERMINATE_CODE: &str = highlight_rust!(r#"view! {
    <Checkbox indeterminate=true>
        <Label>"Select all"</Label>
    </Checkbox>
}"#);

#[component]
pub fn CheckboxPage() -> impl IntoView {
    let checked = RwSignal::new(false);
    let checked_signal: Signal<bool> = checked.into();

    let label_checked = RwSignal::new(false);
    let label_checked_signal: Signal<bool> = label_checked.into();

    view! {
        <div class="page">
            <h1>"Checkbox"</h1>
            <p class="page-description">"A controlled checkbox with label integration."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
                <div class="demo-row">
                    <Checkbox
                        checked=checked_signal
                        on_change=Callback::new(move |v| checked.set(v))
                    />
                    <span>"Accept terms"</span>
                </div>
                <p class="status-text mt-sm">
                    "Checked: " {move || checked.get().to_string()}
                </p>
            </ExampleCard>

            <ExampleCard title="With Label & Description" code=LABEL_CODE>
                <div class="demo-row">
                    <Checkbox
                        checked=label_checked_signal
                        on_change=Callback::new(move |v| label_checked.set(v))
                    >
                        <Label>"Subscribe to newsletter"</Label>
                        <Description>"We'll send you updates about new features."</Description>
                    </Checkbox>
                </div>
                <p class="status-text mt-sm">
                    "Subscribed: " {move || label_checked.get().to_string()}
                </p>
            </ExampleCard>

            <ExampleCard title="Disabled" code=DISABLED_CODE>
                <div class="demo-row mb-sm">
                    <Checkbox disabled=true />
                    <span>"Disabled unchecked"</span>
                </div>
                <div class="demo-row">
                    <Checkbox default_checked=true disabled=true />
                    <span>"Disabled checked"</span>
                </div>
            </ExampleCard>

            <ExampleCard title="Indeterminate" code=INDETERMINATE_CODE>
                <div class="demo-row">
                    <Checkbox indeterminate=true>
                        <Label>"Select all"</Label>
                    </Checkbox>
                </div>
                <p class="status-text mt-sm">
                    "Shows the mixed/indeterminate state (aria-checked=\"mixed\")."
                </p>
            </ExampleCard>
        </div>
    }
}
