# leptos_headless

Unstyled, accessible UI components for [Leptos](https://leptos.dev) 0.8. Inspired by [Headless UI](https://headlessui.com/).

Components handle accessibility attributes, keyboard navigation, and state management while giving you full control over markup and styling.

## Components

| Component | Description |
|-----------|-------------|
| `Button` | Accessible button with `ButtonType` enum (`Button`, `Submit`, `Reset`) |
| `Checkbox` | Tri-state checkbox (`Checked`, `Unchecked`, `Indeterminate`) with controlled/uncontrolled support |
| `Combobox` | Searchable select with keyboard navigation, generic over selection type `T` |
| `Description` | Registers description IDs for `aria-describedby` |
| `Dialog` | Modal dialog rendered via `<Portal>` with Escape-to-close |
| `Disclosure` | Expandable/collapsible section with controlled/uncontrolled support |
| `Field` | Groups `Label` + `Description` + input for form fields |
| `Label` | Registers label IDs for `aria-labelledby` with click-to-focus |
| `Listbox` | Dropdown select with keyboard navigation, generic over selection type `T` |
| `Menu` | Dropdown menu with keyboard navigation |
| `Popover` | Floating panel toggled by a button |
| `RadioGroup` | Radio button group with arrow-key navigation, generic over value type `T` |
| `Select` | Thin wrapper around native `<select>` |
| `Switch` | Toggle switch with `role="switch"` |
| `Tabs` | Tabbed interface with arrow-key navigation |
| `Transition` | CSS class-based enter/leave transitions |

## Usage

```toml
[dependencies]
leptos_headless = "0.1"
```

All components are enabled by default. Use feature flags for tree-shaking:

```toml
[dependencies]
leptos_headless = { version = "0.1", default-features = false, features = ["tabs", "dialog"] }
```

### Example: Disclosure

```rust
use leptos::prelude::*;
use leptos_headless::prelude::*;

#[component]
fn MyDisclosure() -> impl IntoView {
    view! {
        <Disclosure>
            <DisclosureButton>"Toggle"</DisclosureButton>
            <DisclosurePanel>"Content here"</DisclosurePanel>
        </Disclosure>
    }
}
```

### Example: Listbox with typed selection

```rust
use leptos::prelude::*;
use leptos_headless::prelude::*;

#[component]
fn ColorPicker() -> impl IntoView {
    let (selected, set_selected) = signal(Option::<String>::None);

    view! {
        <Listbox
            value=Signal::derive(move || selected.get())
            on_change=Callback::new(move |val| set_selected.set(val))
        >
            <Label>"Pick a color"</Label>
            <ListboxButton>"Select..."</ListboxButton>
            <ListboxOptions>
                <ListboxOption value="red".to_string()>"Red"</ListboxOption>
                <ListboxOption value="green".to_string()>"Green"</ListboxOption>
                <ListboxOption value="blue".to_string()>"Blue"</ListboxOption>
            </ListboxOptions>
        </Listbox>
    }
}
```

## Design

### Controlled/Uncontrolled pattern

Components that manage state (Disclosure, Tabs, Checkbox, Listbox, Combobox, RadioGroup) use `Controllable<T>` internally. Pass an external `Signal<T>` to control state, or omit it to let the component manage its own state. An optional `on_change` callback fires on state changes.

### Context-based composition

Multi-part components (e.g. `Listbox` + `ListboxButton` + `ListboxOptions` + `ListboxOption`) communicate via Leptos context. Child components must be rendered within their parent — using them outside will panic with a message like:

```
<ListboxButton> must be used within a <Listbox> component
```

### Generic selection

`Listbox`, `Combobox`, and `RadioGroup` are generic over the selection value type `T: Clone + PartialEq + Send + Sync + 'static`. Each option takes a required `value: T` prop.

### Accessibility

- ARIA attributes (`aria-checked`, `aria-expanded`, `aria-selected`, `aria-labelledby`, `aria-describedby`, etc.) are managed automatically
- Keyboard navigation follows [WAI-ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/)
- `data-*` attributes mirror state for CSS styling (`data-open`, `data-checked`, `data-selected`, `data-active`, `data-disabled`)

## Future Work

### Reactive `disabled` prop

Currently `disabled` is a plain `bool` captured once at component creation. It should accept `MaybeProp<bool>` (or equivalent) so that dynamically-computed disabled states update reactively. This affects Listbox, Combobox, RadioGroup, Checkbox, Switch, and their child components that propagate `disabled` through context.

### Focus trap for Dialog

The Dialog component does not yet implement focus trapping or outside-click-to-close. The primitives exist (`focus.rs` with `FocusTrapFeatures`, `outside_click.rs`, `inert.rs`, `scroll_lock.rs`) but are not wired into the Dialog component.

### Typeahead search for Menu and Combobox

Infrastructure for typeahead was removed as dead code. A future implementation should allow users to type characters to jump to matching menu items or filter combobox options.

### Transition via `transitionend` event

The `Transition` component currently uses a configurable timeout (`duration_ms` prop) to determine when the leave transition ends. A more robust implementation would listen to the `transitionend` DOM event to automatically detect when the animation completes.

### Index-based registration ordering

`Tab`, `TabPanel`, `RadioGroupOption`, and similar components auto-register their index at mount time based on insertion order. This means:
- Reordering children silently changes which tab/option is which
- Conditional rendering (`Show`/`if`) can break index assignment
- Mixing explicit `index` props with auto-indexing may cause collisions

An alternative approach using explicit keys or IDs would be more robust but changes the API.

### Form integration

Native form submission support (hidden inputs, form data, `name`/`value` props) is not yet implemented for Checkbox, Switch, RadioGroup, Listbox, or Combobox.

### `Controllable::set` semantics in controlled mode

When externally controlled, `Controllable::set()` fires `on_change` but does not write internally (the parent owns the signal). If the parent ignores the callback, the UI stays in sync with the parent's signal. This is the correct controlled-component contract but is currently undocumented in the code.

### Event listener cleanup

`use_event_listener` and `use_outside_click` do not clean up their event listeners on component unmount. This should use Leptos's `on_cleanup` to remove listeners when the owning scope is disposed.
