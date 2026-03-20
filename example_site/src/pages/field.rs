use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"view! {
    <Field>
        <Label>"Email"</Label>
        <input type="email" placeholder="you@example.com" />
        <Description>"We'll never share your email."</Description>
    </Field>
}"#);

const DISABLED_CODE: &str = highlight_rust!(r#"view! {
    <Field disabled=true>
        <Label>"Email"</Label>
        <input type="email" placeholder="you@example.com" />
        <Description>"This field is disabled."</Description>
    </Field>
}"#);

#[component]
pub fn FieldPage() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"Field"</h1>
            <p class="page-description">"Groups a Label, input, and Description with automatic ARIA wiring."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
                <div class="field-wrapper">
                    <Field>
                        <Label>"Email"</Label>
                        <input type="email" placeholder="you@example.com" />
                        <Description attr:class="field-description">
                            "We'll never share your email."
                        </Description>
                    </Field>
                </div>
            </ExampleCard>

            <ExampleCard title="Disabled Field" code=DISABLED_CODE>
                <div class="field-wrapper">
                    <Field disabled=true>
                        <Label>"Email"</Label>
                        <input type="email" placeholder="you@example.com" />
                        <Description attr:class="field-description">
                            "This field is disabled."
                        </Description>
                    </Field>
                </div>
            </ExampleCard>
        </div>
    }
}
