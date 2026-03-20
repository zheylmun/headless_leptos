use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ThemeMode {
    Light,
    Dark,
}

pub fn provide_theme() {
    let initial = web_sys::window()
        .and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok().flatten())
        .map(|mql| {
            if mql.matches() {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            }
        })
        .unwrap_or(ThemeMode::Dark);

    apply_theme(initial);
    let theme = RwSignal::new(initial);
    provide_context(theme);
}

pub fn use_theme() -> RwSignal<ThemeMode> {
    expect_context::<RwSignal<ThemeMode>>()
}

pub fn toggle_theme() {
    let theme = use_theme();
    let new = match theme.get() {
        ThemeMode::Light => ThemeMode::Dark,
        ThemeMode::Dark => ThemeMode::Light,
    };
    apply_theme(new);
    theme.set(new);
}

fn apply_theme(mode: ThemeMode) {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        match mode {
            ThemeMode::Light => {
                let _ = el.remove_attribute("data-theme");
            }
            ThemeMode::Dark => {
                let _ = el.set_attribute("data-theme", "dark");
            }
        }
    }
}
