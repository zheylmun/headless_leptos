use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"view! {
    <Field>
        <Label>"Country"</Label>
        <Select attr:class="native-select">
            <option value="">"Choose..."</option>
            <option value="us">"United States"</option>
            <option value="uk">"United Kingdom"</option>
            <option value="de">"Germany"</option>
        </Select>
    </Field>
}"#);

#[component]
pub fn SelectPage() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"Select"</h1>
            <p class="page-description">"A native select element with Label integration."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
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
            </ExampleCard>
        </div>
    }
}
