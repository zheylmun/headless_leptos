use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"let plan = RwSignal::new(None::<String>);
let plan_signal: Signal<Option<String>> = plan.into();

view! {
    <RadioGroup value=plan_signal
                on_change=Callback::new(move |v| plan.set(v))>
        <Label>"Select a plan"</Label>
        <RadioGroupOption value="free".to_string()>
            <Label>"Free — $0/mo"</Label>
        </RadioGroupOption>
        <RadioGroupOption value="pro".to_string()>
            <Label>"Pro — $19/mo"</Label>
        </RadioGroupOption>
    </RadioGroup>
}"#;

#[component]
pub fn RadioGroupDemo() -> impl IntoView {
    let plan = RwSignal::new(None::<String>);
    let plan_signal: Signal<Option<String>> = plan.into();

    view! {
        <section id="radio-group" class="component-section">
            <h2>"RadioGroup"</h2>
            <p>"A group of radio options with keyboard navigation."</p>
            <div class="demo-area">
                <RadioGroup
                    value=plan_signal
                    on_change=Callback::new(move |v| plan.set(v))
                >
                    <Label>"Select a plan"</Label>
                    <RadioGroupOption value="free".to_string()>
                        <Label>"Free — $0/mo"</Label>
                    </RadioGroupOption>
                    <RadioGroupOption value="pro".to_string()>
                        <Label>"Pro — $19/mo"</Label>
                    </RadioGroupOption>
                    <RadioGroupOption value="enterprise".to_string()>
                        <Label>"Enterprise — $99/mo"</Label>
                    </RadioGroupOption>
                </RadioGroup>
                <p class="status-text mt-sm">
                    "Selected: " {move || plan.get().unwrap_or_else(|| "None".into())}
                </p>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
