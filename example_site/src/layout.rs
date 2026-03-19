use leptos::prelude::*;
use leptos_router::components::Outlet;

use crate::components::{Header, Sidebar};
use crate::theme::provide_theme;

#[component]
pub fn Layout() -> impl IntoView {
    provide_theme();

    view! {
        <div class="site-layout">
            <Header />
            <Sidebar />
            <main class="page-content">
                <Outlet />
            </main>
        </div>
    }
}
