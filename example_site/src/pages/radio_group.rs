use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let plan = RwSignal::new(None::<String>);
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
}"#);

#[component]
pub fn RadioGroupPage() -> impl IntoView {
    let plan = RwSignal::new(None::<String>);
    let plan_signal: Signal<Option<String>> = plan.into();

    view! {
        <div class="page">
            <h1>"Radio Group"</h1>
            <p class="page-description">"A group of radio options with keyboard navigation."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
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
            </ExampleCard>
        </div>
    }
}
