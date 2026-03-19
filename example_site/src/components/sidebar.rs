use leptos::prelude::*;
use leptos_router::components::A;

struct NavGroup {
    title: &'static str,
    links: &'static [(&'static str, &'static str)],
}

const NAV_GROUPS: &[NavGroup] = &[
    NavGroup {
        title: "Interaction",
        links: &[
            ("/button", "Button"),
            ("/switch", "Switch"),
            ("/checkbox", "Checkbox"),
        ],
    },
    NavGroup {
        title: "Overlay",
        links: &[
            ("/dialog", "Dialog"),
            ("/popover", "Popover"),
            ("/menu", "Menu"),
            ("/disclosure", "Disclosure"),
        ],
    },
    NavGroup {
        title: "Selection",
        links: &[
            ("/listbox", "Listbox"),
            ("/combobox", "Combobox"),
            ("/select", "Select"),
            ("/radio-group", "Radio Group"),
        ],
    },
    NavGroup {
        title: "Layout",
        links: &[("/tabs", "Tabs"), ("/transition", "Transition")],
    },
    NavGroup {
        title: "Form Primitives",
        links: &[
            ("/field", "Field"),
            ("/label", "Label"),
            ("/description", "Description"),
        ],
    },
];

#[component]
pub fn Sidebar() -> impl IntoView {
    view! {
        <nav class="sidebar">
            <A href="/" attr:class="sidebar-brand">"Headless Leptos"</A>
            {NAV_GROUPS
                .iter()
                .map(|group| {
                    view! {
                        <div class="nav-group">
                            <span class="nav-group-title">{group.title}</span>
                            {group
                                .links
                                .iter()
                                .map(|(href, name)| {
                                    view! {
                                        <A href=*href>{*name}</A>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                })
                .collect_view()}
        </nav>
    }
}
