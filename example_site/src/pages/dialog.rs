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

const DESCRIPTION_CODE: &str = highlight_rust!(r#"view! {
    <Dialog open=open_signal
            on_close=Callback::new(move |_: bool| open.set(false))>
        <DialogBackdrop />
        <DialogPanel attr:class="dialog-panel">
            <DialogTitle>"Payment Details"</DialogTitle>
            <Description>"Enter your billing information below."</Description>
            <p>"Form fields would go here..."</p>
            <Button on:click=move |_| open.set(false)>"Done"</Button>
        </DialogPanel>
    </Dialog>
}"#);

const CONFIRM_CODE: &str = highlight_rust!(r#"let confirmed = RwSignal::new(false);

view! {
    <Dialog open=open_signal
            on_close=Callback::new(move |_: bool| open.set(false))>
        <DialogBackdrop />
        <DialogPanel attr:class="dialog-panel">
            <DialogTitle>"Delete item?"</DialogTitle>
            <p>"This action cannot be undone."</p>
            <div class="demo-row">
                <Button on:click=move |_| open.set(false)>"Cancel"</Button>
                <Button on:click=move |_| {
                    confirmed.set(true);
                    open.set(false);
                }>"Delete"</Button>
            </div>
        </DialogPanel>
    </Dialog>
}"#);

#[component]
pub fn DialogPage() -> impl IntoView {
    let open = RwSignal::new(false);
    let open_signal: Signal<bool> = open.into();

    let desc_open = RwSignal::new(false);
    let desc_open_signal: Signal<bool> = desc_open.into();

    let confirm_open = RwSignal::new(false);
    let confirm_open_signal: Signal<bool> = confirm_open.into();
    let confirmed = RwSignal::new(false);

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

            <ExampleCard title="With Description" code=DESCRIPTION_CODE>
                <Button
                    attr:class="hui-btn"
                    on:click=move |_| desc_open.set(true)
                >
                    "Open Dialog"
                </Button>
            </ExampleCard>

            <Dialog
                open=desc_open_signal
                on_close=Callback::new(move |_: bool| desc_open.set(false))
            >
                <DialogBackdrop attr:class="dialog-backdrop" />
                <DialogPanel attr:class="dialog-panel">
                    <DialogTitle>"Payment Details"</DialogTitle>
                    <Description>"Enter your billing information below."</Description>
                    <p>"Form fields would go here..."</p>
                    <Button
                        attr:class="hui-btn"
                        on:click=move |_| desc_open.set(false)
                    >
                        "Done"
                    </Button>
                </DialogPanel>
            </Dialog>

            <ExampleCard title="Confirmation Dialog" code=CONFIRM_CODE>
                <div class="demo-row">
                    <Button
                        attr:class="hui-btn"
                        on:click=move |_| { confirmed.set(false); confirm_open.set(true); }
                    >
                        "Delete Item"
                    </Button>
                    <span class="status-text">
                        {move || if confirmed.get() { "Deleted!" } else { "" }}
                    </span>
                </div>
            </ExampleCard>

            <Dialog
                open=confirm_open_signal
                on_close=Callback::new(move |_: bool| confirm_open.set(false))
            >
                <DialogBackdrop attr:class="dialog-backdrop" />
                <DialogPanel attr:class="dialog-panel">
                    <DialogTitle>"Delete item?"</DialogTitle>
                    <p>"This action cannot be undone. The item will be permanently removed."</p>
                    <div class="demo-row">
                        <Button
                            attr:class="hui-btn"
                            on:click=move |_| confirm_open.set(false)
                        >
                            "Cancel"
                        </Button>
                        <Button
                            attr:class="hui-btn"
                            on:click=move |_| {
                                confirmed.set(true);
                                confirm_open.set(false);
                            }
                        >
                            "Delete"
                        </Button>
                    </div>
                </DialogPanel>
            </Dialog>
        </div>
    }
}
