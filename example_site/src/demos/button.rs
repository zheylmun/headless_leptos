use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"let count = RwSignal::new(0);

view! {
    <Button on:click=move |_| count.update(|c| *c += 1)>
        "Clicked: " {move || count.get()}
    </Button>
    <Button disabled=true>"Disabled"</Button>
    <Button r#type=ButtonType::Submit>"Submit"</Button>
}"#;

#[component]
pub fn ButtonDemo() -> impl IntoView {
    let count = RwSignal::new(0);

    view! {
        <section id="button" class="component-section">
            <h2>"Button"</h2>
            <p>"A headless button with disabled state and type variants."</p>
            <div class="demo-area">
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
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
