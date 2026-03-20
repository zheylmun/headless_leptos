use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn DescriptionPage() -> impl IntoView {
    let (basic_code, basic_demo) = view_and_code!(r#"
        <div class="field-wrapper">
            <Field>
                <Label>"Username"</Label>
                <input type="text" placeholder="jdoe" />
                <Description attr:class="field-description">
                    "Must be 3-20 characters, letters and numbers only."
                </Description>
            </Field>
        </div>
    "#);

    view! {
        <div class="page">
            <h1>"Description"</h1>
            <p class="page-description">"Adds aria-describedby to its sibling input via context."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>
        </div>
    }
}
