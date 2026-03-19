use leptos::prelude::*;
use leptos_headless::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"view! {
    <Tabs>
        <TabList>
            <Tab>"Overview"</Tab>
            <Tab>"Features"</Tab>
            <Tab>"Install"</Tab>
        </TabList>
        <TabPanels>
            <TabPanel>"leptos_headless provides unstyled, accessible components."</TabPanel>
            <TabPanel>"Keyboard navigation, ARIA roles, and data-* attributes."</TabPanel>
            <TabPanel>"cargo add leptos_headless"</TabPanel>
        </TabPanels>
    </Tabs>
}"#;

#[component]
pub fn TabsDemo() -> impl IntoView {
    view! {
        <section id="tabs" class="component-section">
            <h2>"Tabs"</h2>
            <p>"Tabbed interface with keyboard arrow-key navigation."</p>
            <div class="demo-area">
                <Tabs>
                    <TabList>
                        <Tab>"Overview"</Tab>
                        <Tab>"Features"</Tab>
                        <Tab>"Install"</Tab>
                    </TabList>
                    <TabPanels>
                        <TabPanel>
                            <p>"leptos_headless provides a suite of unstyled, fully accessible UI components for Leptos 0.8. Style them however you like."</p>
                        </TabPanel>
                        <TabPanel>
                            <p>"Full keyboard navigation, WAI-ARIA roles, data-* attribute hooks for styling, and controlled/uncontrolled patterns."</p>
                        </TabPanel>
                        <TabPanel>
                            <pre style="color: var(--accent); font-family: var(--mono);">"cargo add leptos_headless"</pre>
                        </TabPanel>
                    </TabPanels>
                </Tabs>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
