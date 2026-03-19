use leptos::prelude::*;

#[component]
pub fn CodeBlock(code: &'static str) -> impl IntoView {
    view! {
        <div class="code-block">
            <pre inner_html=code />
        </div>
    }
}
