use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"let checked = RwSignal::new(false);
let checked_signal: Signal<bool> = checked.into();

view! {
    <Checkbox checked=checked_signal
              on_change=Callback::new(move |v| checked.set(v)) />
    <p>"Checked: " {move || checked.get().to_string()}</p>
}"#;

#[component]
pub fn CheckboxDemo() -> impl IntoView {
    let checked = RwSignal::new(false);
    let checked_signal: Signal<bool> = checked.into();

    view! {
        <section id="checkbox" class="component-section">
            <h2>"Checkbox"</h2>
            <p>"A controlled checkbox with label integration."</p>
            <div class="demo-area">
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
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
