use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn LabelPage() -> impl IntoView {
    let (basic_code, basic_demo) = view_and_code!(r#"
        <div class="field-wrapper label-demo">
            <Field>
                <Label>"Click this label to focus the input"</Label>
                <input type="text" placeholder="Focused!" />
            </Field>
        </div>
    "#);

    view! {
        <div class="page">
            <h1>"Label"</h1>
            <p class="page-description">"A label that clicks to focus its associated input."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>
        </div>
    }
}
