use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let count = RwSignal::new(0);

view! {
    <Button on:click=move |_| count.update(|c| *c += 1)>
        "Clicked: " {move || count.get()}
    </Button>
    <Button disabled=true>"Disabled"</Button>
    <Button r#type=ButtonType::Submit>"Submit"</Button>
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
                    <Button attr:class="hui-btn" disabled=true>
                        "Disabled"
                    </Button>
                    <Button attr:class="hui-btn" r#type=ButtonType::Submit>
                        "Submit"
                    </Button>
                </div>
            </ExampleCard>
        </div>
    }
}
