#![warn(clippy::pedantic)]
// Leptos #[component] functions are called by generated code, so these lints
// produce false positives on every component signature.
#![allow(clippy::must_use_candidate, clippy::needless_pass_by_value)]

pub mod primitives;
pub mod components;

pub mod prelude {
    pub use crate::primitives::id::generate_id;
    pub use crate::primitives::open_closed::{OpenClosedState, use_open_closed};
    pub use crate::primitives::controllable::Controllable;
    pub use crate::primitives::keyboard::Key;
    pub use crate::primitives::data_attrs::DataState;
    pub use crate::primitives::focus::{FocusDirection, FocusResult, FocusTrapFeatures, focus_in, get_focusable_elements};
    pub use crate::primitives::aria::{build_labelledby, build_describedby};
    pub use crate::primitives::scroll_lock::{lock_scroll, ScrollLockGuard};
    pub use crate::primitives::inert::InertGuard;

    #[cfg(feature = "button")]
    pub use crate::components::button::{Button, ButtonType};

    #[cfg(feature = "checkbox")]
    pub use crate::components::checkbox::{Checkbox, CheckboxState};

    #[cfg(feature = "combobox")]
    pub use crate::components::combobox::{Combobox, ComboboxInput, ComboboxButton, ComboboxOptions, ComboboxOption};

    #[cfg(feature = "description")]
    pub use crate::components::description::{Description, DescriptionContext};

    #[cfg(feature = "dialog")]
    pub use crate::components::dialog::{Dialog, DialogPanel, DialogTitle, DialogBackdrop};

    #[cfg(feature = "disclosure")]
    pub use crate::components::disclosure::{Disclosure, DisclosureButton, DisclosurePanel};

    #[cfg(feature = "field")]
    pub use crate::components::field::{Field, Fieldset, Legend};

    #[cfg(feature = "label")]
    pub use crate::components::label::{Label, LabelContext};

    #[cfg(feature = "listbox")]
    pub use crate::components::listbox::{Listbox, ListboxButton, ListboxOptions, ListboxOption};

    #[cfg(feature = "menu")]
    pub use crate::components::menu::{Menu, MenuButton, MenuItems, MenuItem};

    #[cfg(feature = "popover")]
    pub use crate::components::popover::{Popover, PopoverButton, PopoverPanel};

    #[cfg(feature = "radio_group")]
    pub use crate::components::radio_group::{RadioGroup, RadioGroupOption};

    #[cfg(feature = "select")]
    pub use crate::components::select::Select;

    #[cfg(feature = "switch")]
    pub use crate::components::switch::Switch;

    #[cfg(feature = "tabs")]
    pub use crate::components::tabs::{Tabs, TabList, Tab, TabPanels, TabPanel};

    #[cfg(feature = "transition")]
    pub use crate::components::transition::Transition;
}
