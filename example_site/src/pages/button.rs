use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let count = RwSignal::new(0);

view! {
    <Button on:click=move |_| count.update(|c| *c += 1)>
        "Clicked: " {move || count.get()}
    </Button>
}"#);

const TYPES_CODE: &str = highlight_rust!(r#"view! {
    <Button r#type=ButtonType::Button>"Button"</Button>
    <Button r#type=ButtonType::Submit>"Submit"</Button>
    <Button r#type=ButtonType::Reset>"Reset"</Button>
}"#);

const DISABLED_CODE: &str = highlight_rust!(r#"view! {
    <Button disabled=true>"Disabled"</Button>
}"#);

#[component]
pub fn ButtonPage() -> impl IntoView {
    let count = RwSignal::new(0);

    view! {
        <div class="page">
            <h1>"Button"</h1>
            <p class="page-description">"A headless button with disabled state and type variants."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
                <div class="demo-row">
                    <Button
                        attr:class="hui-btn"
                        on:click=move |_| count.update(|c| *c += 1)
                    >
                        "Clicked: " {move || count.get()}
                    </Button>
                </div>
            </ExampleCard>

            <ExampleCard title="Button Types" code=TYPES_CODE>
                <div class="demo-row">
                    <Button attr:class="hui-btn" r#type=ButtonType::Button>
                        "Button"
                    </Button>
                    <Button attr:class="hui-btn" r#type=ButtonType::Submit>
                        "Submit"
                    </Button>
                    <Button attr:class="hui-btn" r#type=ButtonType::Reset>
                        "Reset"
                    </Button>
                </div>
            </ExampleCard>

            <ExampleCard title="Disabled" code=DISABLED_CODE>
                <div class="demo-row">
                    <Button attr:class="hui-btn" disabled=true>
                        "Disabled"
                    </Button>
                </div>
            </ExampleCard>
        </div>
    }
}
