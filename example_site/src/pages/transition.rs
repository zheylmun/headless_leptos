use leptos::prelude::*;
use headless_leptos::prelude::Button;
use headless_leptos::prelude::Transition as HuiTransition;

use highlight_macro::view_and_code;
use crate::components::ExampleCard;

#[component]
pub fn TransitionPage() -> impl IntoView {
    let show = RwSignal::new(true);
    let show_signal: Signal<bool> = show.into();

    let show_slide = RwSignal::new(true);
    let show_slide_signal: Signal<bool> = show_slide.into();

    let show_slow = RwSignal::new(true);
    let show_slow_signal: Signal<bool> = show_slow.into();

    let (basic_code, basic_demo) = view_and_code!(r#"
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
    "#);

    let (slide_code, slide_demo) = view_and_code!(r#"
        <Button
            attr:class="hui-btn mb-sm"
            on:click=move |_| show_slide.update(|s| *s = !*s)
        >
            {move || if show_slide.get() { "Hide" } else { "Show" }}
        </Button>
        <div class="mt-sm">
            <HuiTransition
                show=show_slide_signal
                enter="slide-enter".to_string()
                enter_from="slide-enter-from".to_string()
                enter_to="slide-enter-to".to_string()
                leave="slide-leave".to_string()
                leave_from="slide-leave-from".to_string()
                leave_to="slide-leave-to".to_string()
            >
                <div class="transition-box">"Slide!"</div>
            </HuiTransition>
        </div>
    "#);

    let (duration_code, duration_demo) = view_and_code!(r#"
        <Button
            attr:class="hui-btn mb-sm"
            on:click=move |_| show_slow.update(|s| *s = !*s)
        >
            {move || if show_slow.get() { "Hide" } else { "Show" }}
        </Button>
        <div class="mt-sm">
            <HuiTransition
                show=show_slow_signal
                enter="fade-enter-slow".to_string()
                enter_from="fade-enter-from".to_string()
                enter_to="fade-enter-to".to_string()
                leave="fade-leave-slow".to_string()
                leave_from="fade-leave-from".to_string()
                leave_to="fade-leave-to".to_string()
                duration_ms=800
            >
                <div class="transition-box">"Slow"</div>
            </HuiTransition>
        </div>
    "#);

    view! {
        <div class="page">
            <h1>"Transition"</h1>
            <p class="page-description">"CSS class-based enter/leave transitions."</p>

            <ExampleCard title="Basic Fade" code=basic_code>
                {basic_demo}
            </ExampleCard>

            <ExampleCard title="Slide Animation" code=slide_code>
                {slide_demo}
            </ExampleCard>

            <ExampleCard title="Custom Duration" code=duration_code>
                {duration_demo}
            </ExampleCard>
        </div>
    }
}
