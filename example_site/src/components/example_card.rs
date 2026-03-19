use leptos::prelude::*;

use crate::components::CodeBlock;

#[component]
pub fn ExampleCard(
    title: &'static str,
    code: &'static str,
    children: Children,
) -> impl IntoView {
    let show_code = RwSignal::new(false);

    view! {
        <div class="example-card">
            <div class="example-card-header">
                <span class="example-card-title">{title}</span>
                <div class="example-card-tabs">
                    <button
                        class:active=move || !show_code.get()
                        on:click=move |_| show_code.set(false)
                    >
                        "Preview"
                    </button>
                    <button
                        class:active=move || show_code.get()
                        on:click=move |_| show_code.set(true)
                    >
                        "Code"
                    </button>
                </div>
            </div>
            <div class="example-card-body">
                <div
                    class="dot-grid example-preview"
                    style:display=move || if show_code.get() { "none" } else { "" }
                >
                    {children()}
                </div>
                <div style:display=move || if show_code.get() { "" } else { "none" }>
                    <CodeBlock code=code />
                </div>
            </div>
        </div>
    }
}
