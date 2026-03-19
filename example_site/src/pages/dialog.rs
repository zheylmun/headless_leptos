use leptos::prelude::*;
use headless_leptos::prelude::*;

use highlight_macro::highlight_rust;
use crate::components::ExampleCard;

const BASIC_CODE: &str = highlight_rust!(r#"let open = RwSignal::new(false);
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
}"#);

#[component]
pub fn DialogPage() -> impl IntoView {
    let open = RwSignal::new(false);
    let open_signal: Signal<bool> = open.into();

    view! {
        <div class="page">
            <h1>"Dialog"</h1>
            <p class="page-description">"A modal dialog with backdrop, title, and escape-to-close."</p>

            <ExampleCard title="Basic Usage" code=BASIC_CODE>
                <Button
                    attr:class="hui-btn"
                    on:click=move |_| open.set(true)
                >
                    "Open Dialog"
                </Button>
            </ExampleCard>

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
        </div>
    }
}
