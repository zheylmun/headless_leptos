use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let selected = RwSignal::new(None::<String>);
let selected_signal: Signal<Option<String>> = selected.into();

view! {
    <Listbox value=selected_signal
             on_change=Callback::new(move |v| selected.set(v))>
        <ListboxButton>
            {move || selected.get().unwrap_or("Pick a color".into())}
        </ListboxButton>
        <ListboxOptions>
            <ListboxOption value="Red".to_string()>"Red"</ListboxOption>
            // ...
        </ListboxOptions>
    </Listbox>
}"#);

#[component]
pub fn ListboxPage() -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let selected_signal: Signal<Option<String>> = selected.into();

    view! {
        <div class="page">
            <h1>"Listbox"</h1>
            <p class="page-description">"A custom select dropdown with keyboard navigation."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
                <div class="listbox-wrapper">
                    <Listbox
                        value=selected_signal
                        on_change=Callback::new(move |v| selected.set(v))
                    >
                        <ListboxButton attr:class="listbox-trigger">
                            {move || selected.get().unwrap_or_else(|| "Pick a color".into())}
                        </ListboxButton>
                        <ListboxOptions>
                            <ListboxOption value="Red".to_string()>"Red"</ListboxOption>
                            <ListboxOption value="Green".to_string()>"Green"</ListboxOption>
                            <ListboxOption value="Blue".to_string()>"Blue"</ListboxOption>
                            <ListboxOption value="Purple".to_string()>"Purple"</ListboxOption>
                            <ListboxOption value="Orange".to_string()>"Orange"</ListboxOption>
                        </ListboxOptions>
                    </Listbox>
                </div>
                <p class="status-text mt-sm">
                    "Selected: " {move || selected.get().unwrap_or_else(|| "None".into())}
                </p>
            </ExampleCard>
        </div>
    }
}
