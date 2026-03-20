use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn TabsPage() -> impl IntoView {
    let active = RwSignal::new(0usize);
    let active_signal: Signal<usize> = active.into();

    let (basic_code, basic_demo) = view_and_code!(r#"
        <Tabs>
            <TabList>
                <Tab>"Overview"</Tab>
                <Tab>"Features"</Tab>
                <Tab>"Install"</Tab>
            </TabList>
            <TabPanels>
                <TabPanel>
                    <p>"Headless Leptos provides a suite of unstyled, fully accessible UI components for Leptos 0.8. Style them however you like."</p>
                </TabPanel>
                <TabPanel>
                    <p>"Full keyboard navigation, WAI-ARIA roles, data-* attribute hooks for styling, and controlled/uncontrolled patterns."</p>
                </TabPanel>
                <TabPanel>
                    <pre style="color: var(--bp-fg); font-family: var(--mono);">"cargo add headless_leptos"</pre>
                </TabPanel>
            </TabPanels>
        </Tabs>
    "#);

    let (disabled_code, disabled_demo) = view_and_code!(r#"
        <Tabs>
            <TabList>
                <Tab>"Active"</Tab>
                <Tab disabled=true>"Disabled"</Tab>
                <Tab>"Also Active"</Tab>
            </TabList>
            <TabPanels>
                <TabPanel>
                    <p>"This tab works normally."</p>
                </TabPanel>
                <TabPanel>
                    <p>"You should never see this."</p>
                </TabPanel>
                <TabPanel>
                    <p>"Arrow keys skip the disabled tab."</p>
                </TabPanel>
            </TabPanels>
        </Tabs>
    "#);

    let (default_code, default_demo) = view_and_code!(r#"
        <Tabs default_index=2>
            <TabList>
                <Tab>"First"</Tab>
                <Tab>"Second"</Tab>
                <Tab>"Third"</Tab>
            </TabList>
            <TabPanels>
                <TabPanel>
                    <p>"First panel"</p>
                </TabPanel>
                <TabPanel>
                    <p>"Second panel"</p>
                </TabPanel>
                <TabPanel>
                    <p>"This panel is shown by default."</p>
                </TabPanel>
            </TabPanels>
        </Tabs>
    "#);

    let (controlled_code, controlled_demo) = view_and_code!(r#"
        <Tabs
            selected_index=active_signal
            on_change=Callback::new(move |i| active.set(i))
        >
            <TabList>
                <Tab>"One"</Tab>
                <Tab>"Two"</Tab>
                <Tab>"Three"</Tab>
            </TabList>
            <TabPanels>
                <TabPanel>
                    <p>"Panel one"</p>
                </TabPanel>
                <TabPanel>
                    <p>"Panel two"</p>
                </TabPanel>
                <TabPanel>
                    <p>"Panel three"</p>
                </TabPanel>
            </TabPanels>
        </Tabs>
        <p class="status-text mt-sm">
            "Active index: " {move || active.get()}
        </p>
    "#);

    view! {
        <div class="page">
            <h1>"Tabs"</h1>
            <p class="page-description">"Tabbed interface with keyboard arrow-key navigation."</p>

            <ExampleCard title="Basic Usage" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="Disabled Tab" code=disabled_code>
                {disabled_demo}
            </ExampleCard>

            <ExampleCard title="Default Selected" code=default_code>
                {default_demo}
            </ExampleCard>

            <ExampleCard title="Controlled" code=controlled_code>
                {controlled_demo}
            </ExampleCard>
        </div>
    }
}
