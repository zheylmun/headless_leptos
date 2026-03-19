use leptos::prelude::*;
use leptos_headless::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"let selected = RwSignal::new(None::<String>);
let selected_signal: Signal<Option<String>> = selected.into();

view! {
    <Combobox value=selected_signal
              on_change=Callback::new(move |v| selected.set(v))>
        <div class="combobox-input-row">
            <ComboboxInput>{()}</ComboboxInput>
            <ComboboxButton>"▾"</ComboboxButton>
        </div>
        <ComboboxOptions>
            <ComboboxOption value="Apple".to_string()>"Apple"</ComboboxOption>
            // ...
        </ComboboxOptions>
    </Combobox>
}"#;

#[component]
pub fn ComboboxDemo() -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let selected_signal: Signal<Option<String>> = selected.into();

    view! {
        <section id="combobox" class="component-section">
            <h2>"Combobox"</h2>
            <p>"A filterable dropdown with text input."</p>
            <div class="demo-area">
                <div class="combobox-wrapper">
                    <Combobox
                        value=selected_signal
                        on_change=Callback::new(move |v| selected.set(v))
                    >
                        <div class="combobox-input-row">
                            <ComboboxInput />
                            <ComboboxButton>"▾"</ComboboxButton>
                        </div>
                        <ComboboxOptions>
                            <ComboboxOption value="Apple".to_string()>"Apple"</ComboboxOption>
                            <ComboboxOption value="Banana".to_string()>"Banana"</ComboboxOption>
                            <ComboboxOption value="Cherry".to_string()>"Cherry"</ComboboxOption>
                            <ComboboxOption value="Date".to_string()>"Date"</ComboboxOption>
                            <ComboboxOption value="Elderberry".to_string()>"Elderberry"</ComboboxOption>
                            <ComboboxOption value="Fig".to_string()>"Fig"</ComboboxOption>
                            <ComboboxOption value="Grape".to_string()>"Grape"</ComboboxOption>
                        </ComboboxOptions>
                    </Combobox>
                </div>
                <p class="status-text mt-sm">
                    "Selected: " {move || selected.get().unwrap_or_else(|| "None".into())}
                </p>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
