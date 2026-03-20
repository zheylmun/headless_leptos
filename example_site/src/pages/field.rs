use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn FieldPage() -> impl IntoView {
    let (basic_code, basic_demo) = view_and_code!(r#"
        <div class="field-wrapper">
            <Field>
                <Label>"Email"</Label>
                <input type="email" placeholder="you@example.com" />
                <Description attr:class="field-description">
                    "We'll never share your email."
                </Description>
            </Field>
        </div>
    "#);

    let (disabled_code, disabled_demo) = view_and_code!(r#"
        <div class="field-wrapper">
            <Field disabled=true>
                <Label>"Email"</Label>
                <input type="email" placeholder="you@example.com" disabled />
                <Description attr:class="field-description">
                    "This field is disabled."
                </Description>
            </Field>
        </div>
    "#);

    view! {
        <div class="page">
            <h1>"Field"</h1>
            <p class="page-description">"Groups a Label, input, and Description with automatic ARIA wiring."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="Disabled Field" code=disabled_code>
                {disabled_demo}
            </ExampleCard>
        </div>
    }
}
