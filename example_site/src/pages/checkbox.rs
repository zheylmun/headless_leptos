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

#[component]
pub fn CheckboxPage() -> impl IntoView {
    let checked = RwSignal::new(false);
    let checked_signal: Signal<bool> = checked.into();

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
        </div>
    }
}
