use leptos::prelude::*;
use headless_leptos::prelude::*;

use crate::demos::CodeBlock;

const CODE: &str = r#"let open = RwSignal::new(false);
let open_signal: Signal<bool> = open.into();

view! {
    <Button on:click=move |_| open.set(true)>"Open Dialog"</Button>
    <Dialog open=open_signal
            on_close=Callback::new(move |_: bool| open.set(false))>
        <DialogBackdrop />
        <DialogPanel attr:class="dialog-panel">
            <DialogTitle>"Confirm Action"</DialogTitle>
            <p>"Are you sure you want to proceed?"</p>
            <Button on:click=move |_| open.set(false)>"Close"</Button>
        </DialogPanel>
    </Dialog>
}"#;

#[component]
pub fn DialogDemo() -> impl IntoView {
    let open = RwSignal::new(false);
    let open_signal: Signal<bool> = open.into();

    view! {
        <section id="dialog" class="component-section">
            <h2>"Dialog"</h2>
            <p>"A modal dialog with backdrop, title, and escape-to-close."</p>
            <div class="demo-area">
                <Button
                    attr:class="hui-btn"
                    on:click=move |_| open.set(true)
                >
                    "Open Dialog"
                </Button>
            </div>
            <Dialog
                open=open_signal
                on_close=Callback::new(move |_: bool| open.set(false))
            >
                <DialogBackdrop attr:class="dialog-backdrop" />
                <DialogPanel attr:class="dialog-panel">
                    <DialogTitle>"Confirm Action"</DialogTitle>
                    <p>"Are you sure you want to proceed with this action?"</p>
                    <Button
                        attr:class="hui-btn"
                        on:click=move |_| open.set(false)
                    >
                        "Close"
                    </Button>
                </DialogPanel>
            </Dialog>
            <CodeBlock code=CODE />
        </section>
    }
}
