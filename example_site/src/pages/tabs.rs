use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"view! {
    <Tabs>
        <TabList>
            <Tab>"Overview"</Tab>
            <Tab>"Features"</Tab>
            <Tab>"Install"</Tab>
        </TabList>
        <TabPanels>
            <TabPanel>"Headless Leptos provides unstyled, accessible components."</TabPanel>
            <TabPanel>"Keyboard navigation, ARIA roles, and data-* attributes."</TabPanel>
            <TabPanel>"cargo add headless_leptos"</TabPanel>
        </TabPanels>
    </Tabs>
}"#);

#[component]
pub fn TabsPage() -> impl IntoView {
    view! {
        <div class="page">
            <h1>"Tabs"</h1>
            <p class="page-description">"Tabbed interface with keyboard arrow-key navigation."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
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
                            <pre style="color: var(--accent); font-family: var(--mono);">"cargo add headless_leptos"</pre>
                        </TabPanel>
                    </TabPanels>
                </Tabs>
            </ExampleCard>
        </div>
    }
}
