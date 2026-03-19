use leptos::prelude::*;
use headless_leptos::prelude::Button;
use headless_leptos::prelude::Transition as HuiTransition;

use crate::demos::CodeBlock;

const CODE: &str = r#"let show = RwSignal::new(true);
let show_signal: Signal<bool> = show.into();

view! {
    <Button on:click=move |_| show.update(|s| *s = !*s)>
        {move || if show.get() { "Hide" } else { "Show" }}
    </Button>
    <Transition
        show=show_signal
        enter="fade-enter".to_string()
        enter_from="fade-enter-from".to_string()
        enter_to="fade-enter-to".to_string()
        leave="fade-leave".to_string()
        leave_from="fade-leave-from".to_string()
        leave_to="fade-leave-to".to_string()
    >
        <div class="transition-box">"Hello!"</div>
    </Transition>
}"#;

#[component]
pub fn TransitionDemo() -> impl IntoView {
    let show = RwSignal::new(true);
    let show_signal: Signal<bool> = show.into();

    view! {
        <section id="transition" class="component-section">
            <h2>"Transition"</h2>
            <p>"CSS class-based enter/leave transitions."</p>
            <div class="demo-area">
                <Button
                    attr:class="hui-btn mb-sm"
                    on:click=move |_| show.update(|s| *s = !*s)
                >
                    {move || if show.get() { "Hide" } else { "Show" }}
                </Button>
                <div class="mt-sm">
                    <HuiTransition
                        show=show_signal
                        enter="fade-enter".to_string()
                        enter_from="fade-enter-from".to_string()
                        enter_to="fade-enter-to".to_string()
                        leave="fade-leave".to_string()
                        leave_from="fade-leave-from".to_string()
                        leave_to="fade-leave-to".to_string()
                    >
                        <div class="transition-box">"Hello!"</div>
                    </HuiTransition>
                </div>
            </div>
            <CodeBlock code=CODE />
        </section>
    }
}
