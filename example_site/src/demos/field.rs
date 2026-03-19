use leptos::prelude::*;
use leptos_headless::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"view! {
    <Field>
        <Label>"Email"</Label>
        <input type="email" placeholder="you@example.com" />
        <Description>"We'll never share your email."</Description>
    </Field>
}"#;

#[component]
pub fn FieldDemo() -> impl IntoView {
    view! {
        <section id="field" class="component-section">
            <h2>"Field"</h2>
            <p>"Groups a Label, input, and Description with automatic ARIA wiring."</p>
            <div class="demo-area">
                <div class="field-wrapper">
                    <Field>
                        <Label>"Email"</Label>
                        <input type="email" placeholder="you@example.com" />
                        <Description attr:class="field-description">
                            "We'll never share your email."
                        </Description>
                    </Field>
                </div>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
