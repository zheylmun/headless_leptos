use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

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

    let (basic_code, basic_demo) = view_and_code!(r#"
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
    "#);

    let (desc_code, desc_demo) = view_and_code!(r#"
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
    "#);

    let (disabled_options_code, disabled_options_demo) = view_and_code!(r#"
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
    "#);

    let (disabled_group_code, disabled_group_demo) = view_and_code!(r#"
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
    "#);

    view! {
        <div class="page">
            <h1>"Radio Group"</h1>
            <p class="page-description">"A group of radio options with keyboard navigation."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="With Descriptions" code=desc_code>
                {desc_demo}
            </ExampleCard>

            <ExampleCard title="Disabled Options" code=disabled_options_code>
                {disabled_options_demo}
            </ExampleCard>

            <ExampleCard title="Disabled Group" code=disabled_group_code>
                {disabled_group_demo}
            </ExampleCard>
        </div>
    }
}
