use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn ButtonPage() -> impl IntoView {
    let count = RwSignal::new(0);

    let (basic_code, basic_demo) = view_and_code!(r#"
        <div class="demo-row">
            <Button
                attr:class="hui-btn"
                on:click=move |_| count.update(|c| *c += 1)
            >
                "Clicked: " {move || count.get()}
            </Button>
        </div>
    "#);

    let (types_code, types_demo) = view_and_code!(r#"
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
    "#);

    let (disabled_code, disabled_demo) = view_and_code!(r#"
        <div class="demo-row">
            <Button attr:class="hui-btn" disabled=true>
                "Disabled"
            </Button>
        </div>
    "#);

    view! {
        <div class="page">
            <h1>"Button"</h1>
            <p class="page-description">"A headless button with disabled state and type variants."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="Button Types" code=types_code>
                {types_demo}
            </ExampleCard>

            <ExampleCard title="Disabled" code=disabled_code>
                {disabled_demo}
            </ExampleCard>
        </div>
    }
}
