use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"view! {
    <Field>
        <Label>"Country"</Label>
        <Select attr:class="native-select">
            <option value="">"Choose..."</option>
            <option value="us">"United States"</option>
            <option value="uk">"United Kingdom"</option>
            <option value="de">"Germany"</option>
        </Select>
    </Field>
}"#;

#[component]
pub fn SelectDemo() -> impl IntoView {
    view! {
        <section id="select" class="component-section">
            <h2>"Select"</h2>
            <p>"A native select element with Label integration."</p>
            <div class="demo-area">
                <div class="field-wrapper">
                    <Field>
                        <Label>"Country"</Label>
                        <Select attr:class="native-select">
                            <option value="">"Choose..."</option>
                            <option value="us">"United States"</option>
                            <option value="uk">"United Kingdom"</option>
                            <option value="de">"Germany"</option>
                            <option value="jp">"Japan"</option>
                        </Select>
                    </Field>
                </div>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
