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

const LABEL_CODE: &str = highlight_rust!(r#"view! {
    <Combobox value=selected_signal
              on_change=Callback::new(move |v| selected.set(v))>
        <Label>"Favorite fruit"</Label>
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

const DISABLED_OPTIONS_CODE: &str = highlight_rust!(r#"view! {
    <Combobox value=selected_signal
              on_change=Callback::new(move |v| selected.set(v))>
        <div class="combobox-input-row">
            <ComboboxInput />
            <ComboboxButton>"▾"</ComboboxButton>
        </div>
        <ComboboxOptions>
            <ComboboxOption value="Apple".to_string()>"Apple"</ComboboxOption>
            <ComboboxOption value="Banana".to_string()>"Banana"</ComboboxOption>
            <ComboboxOption value="Cherry".to_string() disabled=true>
                "Cherry (seasonal)"
            </ComboboxOption>
            <ComboboxOption value="Date".to_string()>"Date"</ComboboxOption>
        </ComboboxOptions>
    </Combobox>
}"#);

const DISABLED_COMBOBOX_CODE: &str = highlight_rust!(r#"view! {
    <Combobox value=selected_signal
              on_change=Callback::new(move |v| selected.set(v))
              disabled=true>
        <div class="combobox-input-row">
            <ComboboxInput />
            <ComboboxButton>"▾"</ComboboxButton>
        </div>
        <ComboboxOptions>
            <ComboboxOption value="A".to_string()>"Option A"</ComboboxOption>
            <ComboboxOption value="B".to_string()>"Option B"</ComboboxOption>
        </ComboboxOptions>
    </Combobox>
}"#);

#[component]
pub fn ComboboxPage() -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let selected_signal: Signal<Option<String>> = selected.into();

    let label_selected = RwSignal::new(None::<String>);
    let label_selected_signal: Signal<Option<String>> = label_selected.into();

    let disabled_selected = RwSignal::new(None::<String>);
    let disabled_selected_signal: Signal<Option<String>> = disabled_selected.into();

    let combobox_disabled_selected = RwSignal::new(None::<String>);
    let combobox_disabled_signal: Signal<Option<String>> = combobox_disabled_selected.into();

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

            <ExampleCard title="With Label" code=LABEL_CODE>
                <div class="combobox-wrapper">
                    <Combobox
                        value=label_selected_signal
                        on_change=Callback::new(move |v| label_selected.set(v))
                    >
                        <Label>"Favorite fruit"</Label>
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
                        </ComboboxOptions>
                    </Combobox>
                </div>
                <p class="status-text mt-sm">
                    "Selected: " {move || label_selected.get().unwrap_or_else(|| "None".into())}
                </p>
            </ExampleCard>

            <ExampleCard title="Disabled Options" code=DISABLED_OPTIONS_CODE>
                <div class="combobox-wrapper">
                    <Combobox
                        value=disabled_selected_signal
                        on_change=Callback::new(move |v| disabled_selected.set(v))
                    >
                        <div class="combobox-input-row">
                            <ComboboxInput />
                            <ComboboxButton>"▾"</ComboboxButton>
                        </div>
                        <ComboboxOptions>
                            <ComboboxOption value="Apple".to_string()>"Apple"</ComboboxOption>
                            <ComboboxOption value="Banana".to_string()>"Banana"</ComboboxOption>
                            <ComboboxOption value="Cherry".to_string() disabled=true>"Cherry (seasonal)"</ComboboxOption>
                            <ComboboxOption value="Date".to_string()>"Date"</ComboboxOption>
                            <ComboboxOption value="Fig".to_string()>"Fig"</ComboboxOption>
                        </ComboboxOptions>
                    </Combobox>
                </div>
                <p class="status-text mt-sm">
                    "Selected: " {move || disabled_selected.get().unwrap_or_else(|| "None".into())}
                </p>
            </ExampleCard>

            <ExampleCard title="Disabled Combobox" code=DISABLED_COMBOBOX_CODE>
                <div class="combobox-wrapper">
                    <Combobox
                        value=combobox_disabled_signal
                        on_change=Callback::new(move |v| combobox_disabled_selected.set(v))
                        disabled=true
                    >
                        <div class="combobox-input-row">
                            <ComboboxInput />
                            <ComboboxButton>"▾"</ComboboxButton>
                        </div>
                        <ComboboxOptions>
                            <ComboboxOption value="A".to_string()>"Option A"</ComboboxOption>
                            <ComboboxOption value="B".to_string()>"Option B"</ComboboxOption>
                        </ComboboxOptions>
                    </Combobox>
                </div>
            </ExampleCard>
        </div>
    }
}
