use leptos::prelude::*;

use crate::theme::{toggle_theme, use_theme, ThemeMode};

#[component]
pub fn Header() -> impl IntoView {
    let theme = use_theme();

    view! {
        <header class="site-header">
            <span class="header-brand">
                <img src="/logo.svg" alt="" class="header-icon" />
                <span class="header-title">"Headless Leptos"</span>
            </span>
            <button class="theme-toggle" on:click=move |_| toggle_theme()>
                {move || match theme.get() {
                    ThemeMode::Dark => "Light",
                    ThemeMode::Light => "Dark",
                }}
            </button>
        </header>
    }
}
