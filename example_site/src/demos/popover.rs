use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"view! {
    <Popover>
        <PopoverButton>"Toggle Info"</PopoverButton>
        <PopoverPanel>
            <p>"This is a popover panel with extra information."</p>
        </PopoverPanel>
    </Popover>
}"#;

#[component]
pub fn PopoverDemo() -> impl IntoView {
    view! {
        <section id="popover" class="component-section">
            <h2>"Popover"</h2>
            <p>"A floating panel toggled by a button."</p>
            <div class="demo-area">
                <div class="popover-wrapper">
                    <Popover>
                        <PopoverButton attr:class="hui-btn">
                            "Toggle Info"
                        </PopoverButton>
                        <PopoverPanel attr:class="popover-panel">
                            <p>"This is a popover panel with extra information."</p>
                            <p class="mt-sm status-text">"Click the button again or press Escape to close."</p>
                        </PopoverPanel>
                    </Popover>
                </div>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
