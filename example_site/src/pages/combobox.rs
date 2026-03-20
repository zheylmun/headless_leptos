use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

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

    let (basic_code, basic_demo) = view_and_code!(r#"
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
    "#);

    let (label_code, label_demo) = view_and_code!(r#"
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
    "#);

    let (disabled_options_code, disabled_options_demo) = view_and_code!(r#"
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
    "#);

    let (disabled_combobox_code, disabled_combobox_demo) = view_and_code!(r#"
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
    "#);

    view! {
        <div class="page">
            <h1>"Combobox"</h1>
            <p class="page-description">"A filterable dropdown with text input."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="With Label" code=label_code>
                {label_demo}
            </ExampleCard>

            <ExampleCard title="Disabled Options" code=disabled_options_code>
                {disabled_options_demo}
            </ExampleCard>

            <ExampleCard title="Disabled Combobox" code=disabled_combobox_code>
                {disabled_combobox_demo}
            </ExampleCard>
        </div>
    }
}
