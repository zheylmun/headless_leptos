use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn ListboxPage() -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let selected_signal: Signal<Option<String>> = selected.into();

    let label_selected = RwSignal::new(None::<String>);
    let label_selected_signal: Signal<Option<String>> = label_selected.into();

    let disabled_selected = RwSignal::new(None::<String>);
    let disabled_selected_signal: Signal<Option<String>> = disabled_selected.into();

    let listbox_disabled_selected = RwSignal::new(None::<String>);
    let listbox_disabled_signal: Signal<Option<String>> = listbox_disabled_selected.into();

    let uncontrolled_action = RwSignal::new(String::from("Green"));

    let (basic_code, basic_demo) = view_and_code!(r#"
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
    "#);

    let (label_code, label_demo) = view_and_code!(r#"
        <div class="listbox-wrapper">
            <Listbox
                value=label_selected_signal
                on_change=Callback::new(move |v| label_selected.set(v))
            >
                <Label>"Favorite color"</Label>
                <ListboxButton attr:class="listbox-trigger">
                    {move || label_selected.get().unwrap_or_else(|| "Pick a color".into())}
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
            "Selected: " {move || label_selected.get().unwrap_or_else(|| "None".into())}
        </p>
    "#);

    let (disabled_options_code, disabled_options_demo) = view_and_code!(r#"
        <div class="listbox-wrapper">
            <Listbox
                value=disabled_selected_signal
                on_change=Callback::new(move |v| disabled_selected.set(v))
            >
                <ListboxButton attr:class="listbox-trigger">
                    {move || disabled_selected.get().unwrap_or_else(|| "Pick a size".into())}
                </ListboxButton>
                <ListboxOptions>
                    <ListboxOption value="Small".to_string()>"Small"</ListboxOption>
                    <ListboxOption value="Medium".to_string()>"Medium"</ListboxOption>
                    <ListboxOption value="Large".to_string()>"Large"</ListboxOption>
                    <ListboxOption value="XL".to_string() disabled=true>"XL (sold out)"</ListboxOption>
                </ListboxOptions>
            </Listbox>
        </div>
        <p class="status-text mt-sm">
            "Selected: " {move || disabled_selected.get().unwrap_or_else(|| "None".into())}
        </p>
    "#);

    let (disabled_listbox_code, disabled_listbox_demo) = view_and_code!(r#"
        <div class="listbox-wrapper">
            <Listbox
                value=listbox_disabled_signal
                on_change=Callback::new(move |v| listbox_disabled_selected.set(v))
                disabled=true
            >
                <ListboxButton attr:class="listbox-trigger">
                    {move || listbox_disabled_selected.get().unwrap_or_else(|| "Unavailable".into())}
                </ListboxButton>
                <ListboxOptions>
                    <ListboxOption value="A".to_string()>"Option A"</ListboxOption>
                    <ListboxOption value="B".to_string()>"Option B"</ListboxOption>
                </ListboxOptions>
            </Listbox>
        </div>
    "#);

    let (uncontrolled_code, uncontrolled_demo) = view_and_code!(r#"
        <div class="listbox-wrapper">
            <Listbox
                default_value="Green".to_string()
                on_change=Callback::new(move |v: Option<String>| {
                    uncontrolled_action.set(v.unwrap_or_else(|| "None".into()));
                })
            >
                <ListboxButton attr:class="listbox-trigger">
                    "Pick a color"
                </ListboxButton>
                <ListboxOptions>
                    <ListboxOption value="Red".to_string()>"Red"</ListboxOption>
                    <ListboxOption value="Green".to_string()>"Green"</ListboxOption>
                    <ListboxOption value="Blue".to_string()>"Blue"</ListboxOption>
                </ListboxOptions>
            </Listbox>
        </div>
        <p class="status-text mt-sm">
            "Last change: " {move || uncontrolled_action.get()}
        </p>
    "#);

    view! {
        <div class="page">
            <h1>"Listbox"</h1>
            <p class="page-description">"A custom select dropdown with keyboard navigation."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="With Label" code=label_code>
                {label_demo}
            </ExampleCard>

            <ExampleCard title="Disabled Options" code=disabled_options_code>
                {disabled_options_demo}
            </ExampleCard>

            <ExampleCard title="Disabled Listbox" code=disabled_listbox_code>
                {disabled_listbox_demo}
            </ExampleCard>

            <ExampleCard title="Uncontrolled" code=uncontrolled_code>
                {uncontrolled_demo}
            </ExampleCard>
        </div>
    }
}
