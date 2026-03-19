use leptos::prelude::*;

use crate::theme::{toggle_theme, use_theme, ThemeMode};

#[component]
pub fn Header() -> impl IntoView {
    let theme = use_theme();

    view! {
        <header class="site-header">
            <span class="header-title">"Headless Leptos"</span>
            <button class="theme-toggle" on:click=move |_| toggle_theme()>
                {move || match theme.get() {
                    ThemeMode::Dark => "Light",
                    ThemeMode::Light => "Dark",
                }}
            </button>
        </header>
    }
}
