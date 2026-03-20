use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"view! {
    <Popover>
        <PopoverButton>"Toggle Info"</PopoverButton>
        <PopoverPanel>
            <p>"This is a popover panel with extra information."</p>
        </PopoverPanel>
    </Popover>
}"#);

const RICH_CODE: &str = highlight_rust!(r#"view! {
    <Popover>
        <PopoverButton>"Resources"</PopoverButton>
        <PopoverPanel>
            <h4>"Documentation"</h4>
            <p>"Read the full component API reference."</p>
            <h4>"Source Code"</h4>
            <p>"Browse the repository on GitHub."</p>
        </PopoverPanel>
    </Popover>
}"#);

#[component]
pub fn PopoverPage() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"Popover"</h1>
            <p class="page-description">"A floating panel toggled by a button."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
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
            </ExampleCard>

            <ExampleCard title="Rich Content" code=RICH_CODE>
                <div class="popover-wrapper">
                    <Popover>
                        <PopoverButton attr:class="hui-btn">
                            "Resources"
                        </PopoverButton>
                        <PopoverPanel attr:class="popover-panel">
                            <h4 style="font-size: 0.85rem; font-weight: 600; margin-bottom: 4px;">"Documentation"</h4>
                            <p style="font-size: 0.8rem; color: var(--bp-muted); margin-bottom: 12px;">"Read the full component API reference."</p>
                            <h4 style="font-size: 0.85rem; font-weight: 600; margin-bottom: 4px;">"Source Code"</h4>
                            <p style="font-size: 0.8rem; color: var(--bp-muted);">"Browse the repository on GitHub."</p>
                        </PopoverPanel>
                    </Popover>
                </div>
            </ExampleCard>
        </div>
    }
}
