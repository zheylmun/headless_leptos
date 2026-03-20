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

const DESCRIPTION_CODE: &str = highlight_rust!(r#"view! {
    <RadioGroup value=plan_signal
                on_change=Callback::new(move |v| plan.set(v))>
        <Label>"Select a plan"</Label>
        <RadioGroupOption value="free".to_string()>
            <Label>"Free"</Label>
            <Description>"Basic access, 1 project"</Description>
        </RadioGroupOption>
        <RadioGroupOption value="pro".to_string()>
            <Label>"Pro — $19/mo"</Label>
            <Description>"Unlimited projects, priority support"</Description>
        </RadioGroupOption>
    </RadioGroup>
}"#);

const DISABLED_OPTIONS_CODE: &str = highlight_rust!(r#"view! {
    <RadioGroup value=plan_signal
                on_change=Callback::new(move |v| plan.set(v))>
        <Label>"Select a plan"</Label>
        <RadioGroupOption value="free".to_string()>
            <Label>"Free"</Label>
        </RadioGroupOption>
        <RadioGroupOption value="pro".to_string()>
            <Label>"Pro — $19/mo"</Label>
        </RadioGroupOption>
        <RadioGroupOption value="enterprise".to_string() disabled=true>
            <Label>"Enterprise (contact sales)"</Label>
        </RadioGroupOption>
    </RadioGroup>
}"#);

const DISABLED_GROUP_CODE: &str = highlight_rust!(r#"view! {
    <RadioGroup value=plan_signal
                on_change=Callback::new(move |v| plan.set(v))
                disabled=true>
        <Label>"Select a plan"</Label>
        <RadioGroupOption value="free".to_string()>
            <Label>"Free"</Label>
        </RadioGroupOption>
        <RadioGroupOption value="pro".to_string()>
            <Label>"Pro"</Label>
        </RadioGroupOption>
    </RadioGroup>
}"#);

#[component]
pub fn RadioGroupPage() -> impl IntoView {
    let plan = RwSignal::new(None::<String>);
    let plan_signal: Signal<Option<String>> = plan.into();

    let desc_plan = RwSignal::new(None::<String>);
    let desc_plan_signal: Signal<Option<String>> = desc_plan.into();

    let disabled_plan = RwSignal::new(None::<String>);
    let disabled_plan_signal: Signal<Option<String>> = disabled_plan.into();

    let group_disabled_plan = RwSignal::new(None::<String>);
    let group_disabled_signal: Signal<Option<String>> = group_disabled_plan.into();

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

            <ExampleCard title="With Descriptions" code=DESCRIPTION_CODE>
                <RadioGroup
                    value=desc_plan_signal
                    on_change=Callback::new(move |v| desc_plan.set(v))
                >
                    <Label>"Select a plan"</Label>
                    <RadioGroupOption value="free".to_string()>
                        <Label>"Free"</Label>
                        <Description>"Basic access, 1 project"</Description>
                    </RadioGroupOption>
                    <RadioGroupOption value="pro".to_string()>
                        <Label>"Pro — $19/mo"</Label>
                        <Description>"Unlimited projects, priority support"</Description>
                    </RadioGroupOption>
                    <RadioGroupOption value="enterprise".to_string()>
                        <Label>"Enterprise — $99/mo"</Label>
                        <Description>"Custom SLA, dedicated account manager"</Description>
                    </RadioGroupOption>
                </RadioGroup>
                <p class="status-text mt-sm">
                    "Selected: " {move || desc_plan.get().unwrap_or_else(|| "None".into())}
                </p>
            </ExampleCard>

            <ExampleCard title="Disabled Options" code=DISABLED_OPTIONS_CODE>
                <RadioGroup
                    value=disabled_plan_signal
                    on_change=Callback::new(move |v| disabled_plan.set(v))
                >
                    <Label>"Select a plan"</Label>
                    <RadioGroupOption value="free".to_string()>
                        <Label>"Free"</Label>
                    </RadioGroupOption>
                    <RadioGroupOption value="pro".to_string()>
                        <Label>"Pro — $19/mo"</Label>
                    </RadioGroupOption>
                    <RadioGroupOption value="enterprise".to_string() disabled=true>
                        <Label>"Enterprise (contact sales)"</Label>
                    </RadioGroupOption>
                </RadioGroup>
                <p class="status-text mt-sm">
                    "Selected: " {move || disabled_plan.get().unwrap_or_else(|| "None".into())}
                </p>
            </ExampleCard>

            <ExampleCard title="Disabled Group" code=DISABLED_GROUP_CODE>
                <RadioGroup
                    value=group_disabled_signal
                    on_change=Callback::new(move |v| group_disabled_plan.set(v))
                    disabled=true
                >
                    <Label>"Select a plan"</Label>
                    <RadioGroupOption value="free".to_string()>
                        <Label>"Free"</Label>
                    </RadioGroupOption>
                    <RadioGroupOption value="pro".to_string()>
                        <Label>"Pro"</Label>
                    </RadioGroupOption>
                </RadioGroup>
            </ExampleCard>
        </div>
    }
}
