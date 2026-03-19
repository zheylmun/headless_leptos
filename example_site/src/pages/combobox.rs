use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let selected = RwSignal::new(None::<String>);
let selected_signal: Signal<Option<String>> = selected.into();

view! {
    <Combobox value=selected_signal
              on_change=Callback::new(move |v| selected.set(v))>
        <div class="combobox-input-row">
            <ComboboxInput />
            <ComboboxButton>"▾"</ComboboxButton>
        </div>
        <ComboboxOptions>
            <ComboboxOption value="Apple".to_string()>"Apple"</ComboboxOption>
            // ...
        </ComboboxOptions>
    </Combobox>
}"#);

#[component]
pub fn ComboboxPage() -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let selected_signal: Signal<Option<String>> = selected.into();

    view! {
        <div class="page">
            <h1>"Combobox"</h1>
            <p class="page-description">"A filterable dropdown with text input."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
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
            </ExampleCard>
        </div>
    }
}
