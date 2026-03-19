use leptos::prelude::*;

use crate::demos::*;

const COMPONENTS: &[(&str, &str)] = &[
    ("button", "Button"),
    ("checkbox", "Checkbox"),
    ("switch", "Switch"),
    ("disclosure", "Disclosure"),
    ("dialog", "Dialog"),
    ("popover", "Popover"),
    ("menu", "Menu"),
    ("tabs", "Tabs"),
    ("listbox", "Listbox"),
    ("combobox", "Combobox"),
    ("radio-group", "RadioGroup"),
    ("select", "Select"),
    ("field", "Field"),
    ("label", "Label"),
    ("description", "Description"),
    ("transition", "Transition"),
];

#[component]
pub fn App() -> impl IntoView {
    view! {
        <div class="layout">
            <nav class="sidebar">
                <h1>"leptos_headless"</h1>
                {COMPONENTS
                    .iter()
                    .map(|(id, name)| {
                        view! {
                            <a href=format!("#{id}")>{*name}</a>
                        }
                    })
                    .collect_view()}
            </nav>
            <main class="content">
                <ButtonDemo />
                <CheckboxDemo />
                <SwitchDemo />
                <DisclosureDemo />
                <DialogDemo />
                <PopoverDemo />
                <MenuDemo />
                <TabsDemo />
                <ListboxDemo />
                <ComboboxDemo />
                <RadioGroupDemo />
                <SelectDemo />
                <FieldDemo />
                <LabelDemo />
                <DescriptionDemo />
                <TransitionDemo />
            </main>
        </div>
    }
}
