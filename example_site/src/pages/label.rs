use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"view! {
    <Field>
        <Label>"Click me to focus the input"</Label>
        <input type="text" placeholder="Focused!" />
    </Field>
}"#);

#[component]
pub fn LabelPage() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"Label"</h1>
            <p class="page-description">"A label that clicks to focus its associated input."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
                <div class="field-wrapper label-demo">
                    <Field>
                        <Label>"Click this label to focus the input"</Label>
                        <input type="text" placeholder="Focused!" />
                    </Field>
                </div>
            </ExampleCard>
        </div>
    }
}
