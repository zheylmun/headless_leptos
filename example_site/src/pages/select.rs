use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn SelectPage() -> impl IntoView {
    let (basic_code, basic_demo) = view_and_code!(r#"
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
    "#);

    view! {
        <div class="page">
            <h1>"Select"</h1>
            <p class="page-description">"A native select element with Label integration."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>
        </div>
    }
}
