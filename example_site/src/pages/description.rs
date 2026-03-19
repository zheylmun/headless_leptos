use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"view! {
    <Field>
        <Label>"Username"</Label>
        <input type="text" placeholder="jdoe" />
        <Description>"Must be 3-20 characters, letters and numbers only."</Description>
    </Field>
}"#);

#[component]
pub fn DescriptionPage() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"Description"</h1>
            <p class="page-description">"Adds aria-describedby to its sibling input via context."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
                <div class="field-wrapper">
                    <Field>
                        <Label>"Username"</Label>
                        <input type="text" placeholder="jdoe" />
                        <Description attr:class="field-description">
                            "Must be 3-20 characters, letters and numbers only."
                        </Description>
                    </Field>
                </div>
            </ExampleCard>
        </div>
    }
}
