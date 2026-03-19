use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"view! {
    <Field>
        <Label>"Username"</Label>
        <input type="text" placeholder="jdoe" />
        <Description>"Must be 3-20 characters, letters and numbers only."</Description>
    </Field>
}"#;

#[component]
pub fn DescriptionDemo() -> impl IntoView {
    view! {
        <section id="description" class="component-section">
            <h2>"Description"</h2>
            <p>"Adds aria-describedby to its sibling input via context."</p>
            <div class="demo-area">
                <div class="field-wrapper">
                    <Field>
                        <Label>"Username"</Label>
                        <input type="text" placeholder="jdoe" />
                        <Description attr:class="field-description">
                            "Must be 3-20 characters, letters and numbers only."
                        </Description>
                    </Field>
                </div>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
