use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn CheckboxPage() -> impl IntoView {
    let checked = RwSignal::new(false);
    let checked_signal: Signal<bool> = checked.into();

    let label_checked = RwSignal::new(false);
    let label_checked_signal: Signal<bool> = label_checked.into();

    let (basic_code, basic_demo) = view_and_code!(r#"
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
    "#);

    let (label_code, label_demo) = view_and_code!(r#"
        <div class="checkbox-field">
            <Checkbox
                checked=label_checked_signal
                on_change=Callback::new(move |v| label_checked.set(v))
            />
            <div>
                <Label>"Subscribe to newsletter"</Label>
                <Description>"We'll send you updates about new features."</Description>
            </div>
        </div>
        <p class="status-text mt-sm">
            "Subscribed: " {move || label_checked.get().to_string()}
        </p>
    "#);

    let (disabled_code, disabled_demo) = view_and_code!(r#"
        <div class="demo-row mb-sm">
            <Checkbox disabled=true />
            <span>"Disabled unchecked"</span>
        </div>
        <div class="demo-row">
            <Checkbox default_checked=true disabled=true />
            <span>"Disabled checked"</span>
        </div>
    "#);

    let (indeterminate_code, indeterminate_demo) = view_and_code!(r#"
        <div class="checkbox-field">
            <Checkbox indeterminate=true />
            <Label>"Select all"</Label>
        </div>
        <p class="status-text mt-sm">
            "Shows the mixed/indeterminate state (aria-checked=\"mixed\")."
        </p>
    "#);

    view! {
        <div class="page">
            <h1>"Checkbox"</h1>
            <p class="page-description">"A controlled checkbox with label integration."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="With Label & Description" code=label_code>
                {label_demo}
            </ExampleCard>

            <ExampleCard title="Disabled" code=disabled_code>
                {disabled_demo}
            </ExampleCard>

            <ExampleCard title="Indeterminate" code=indeterminate_code>
                {indeterminate_demo}
            </ExampleCard>
        </div>
    }
}
