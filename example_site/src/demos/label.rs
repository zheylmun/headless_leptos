use leptos::prelude::*;
use leptos_headless::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"view! {
    <Field>
        <Label>"Click me to focus the input"</Label>
        <input type="text" placeholder="Focused!" />
    </Field>
}"#;

#[component]
pub fn LabelDemo() -> impl IntoView {
    view! {
        <section id="label" class="component-section">
            <h2>"Label"</h2>
            <p>"A label that clicks to focus its associated input."</p>
            <div class="demo-area">
                <div class="field-wrapper label-demo">
                    <Field>
                        <Label>"Click this label to focus the input"</Label>
                        <input type="text" placeholder="Focused!" />
                    </Field>
                </div>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
