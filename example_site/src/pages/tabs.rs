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

const DISABLED_CODE: &str = highlight_rust!(r#"view! {
    <Tabs>
        <TabList>
            <Tab>"Active"</Tab>
            <Tab disabled=true>"Disabled"</Tab>
            <Tab>"Also Active"</Tab>
        </TabList>
        <TabPanels>
            <TabPanel>"This tab works normally."</TabPanel>
            <TabPanel>"You should never see this."</TabPanel>
            <TabPanel>"Arrow keys skip the disabled tab."</TabPanel>
        </TabPanels>
    </Tabs>
}"#);

const DEFAULT_SELECTED_CODE: &str = highlight_rust!(r#"view! {
    <Tabs default_index=2>
        <TabList>
            <Tab>"First"</Tab>
            <Tab>"Second"</Tab>
            <Tab>"Third"</Tab>
        </TabList>
        <TabPanels>
            <TabPanel>"First panel"</TabPanel>
            <TabPanel>"Second panel"</TabPanel>
            <TabPanel>"This panel is shown by default."</TabPanel>
        </TabPanels>
    </Tabs>
}"#);

const CONTROLLED_CODE: &str = highlight_rust!(r#"let active = RwSignal::new(0usize);
let active_signal: Signal<usize> = active.into();

view! {
    <Tabs selected_index=active_signal
          on_change=Callback::new(move |i| active.set(i))>
        <TabList>
            <Tab>"One"</Tab>
            <Tab>"Two"</Tab>
            <Tab>"Three"</Tab>
        </TabList>
        <TabPanels>
            <TabPanel>"Panel one"</TabPanel>
            <TabPanel>"Panel two"</TabPanel>
            <TabPanel>"Panel three"</TabPanel>
        </TabPanels>
    </Tabs>
    <p>"Active index: " {move || active.get()}</p>
}"#);

#[component]
pub fn TabsPage() -> impl IntoView {
    let active = RwSignal::new(0usize);
    let active_signal: Signal<usize> = active.into();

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
                            <pre style="color: var(--bp-fg); font-family: var(--mono);">"cargo add headless_leptos"</pre>
                        </TabPanel>
                    </TabPanels>
                </Tabs>
            </ExampleCard>

            <ExampleCard title="Disabled Tab" code=DISABLED_CODE>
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
            </ExampleCard>

            <ExampleCard title="Default Selected" code=DEFAULT_SELECTED_CODE>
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
            </ExampleCard>

            <ExampleCard title="Controlled" code=CONTROLLED_CODE>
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
            </ExampleCard>
        </div>
    }
}
