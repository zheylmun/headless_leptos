use bitflags::bitflags;
use wasm_bindgen::prelude::*;

const FOCUSABLE_SELECTOR: &str = "\
    a[href],\
    area[href],\
    button:not([disabled]),\
    input:not([disabled]),\
    select:not([disabled]),\
    textarea:not([disabled]),\
    iframe,\
    [tabindex],\
    [contentEditable=true],\
    details>summary:first-of-type\
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusDirection {
    First,
    Last,
    Next,
    Previous,
    WrapAround,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusResult {
    Success,
    Overflow,
    Underflow,
    Error,
}

bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct FocusTrapFeatures: u8 {
        const INITIAL_FOCUS = 1 << 0;
        const TAB_LOCK      = 1 << 1;
        const RESTORE_FOCUS = 1 << 2;
        const AUTO_FOCUS    = 1 << 3;
    }
}

pub fn get_focusable_elements(container: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(nodes) = container.query_selector_all(FOCUSABLE_SELECTOR) else {
        return Vec::new();
    };

    let mut elements = Vec::new();
    for i in 0..nodes.length() {
        if let Some(node) = nodes.item(i)
            && let Ok(el) = node.dyn_into::<web_sys::HtmlElement>()
            && !is_hidden(&el)
            && el.tab_index() >= 0
        {
            elements.push(el);
        }
    }
    elements
}

pub fn focus_in(
    container: &web_sys::Element,
    direction: FocusDirection,
) -> FocusResult {
    let elements = get_focusable_elements(container);
    if elements.is_empty() {
        return FocusResult::Error;
    }

    let target = match direction {
        FocusDirection::First | FocusDirection::WrapAround => elements.first(),
        FocusDirection::Last => elements.last(),
        FocusDirection::Next | FocusDirection::Previous => {
            let active = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.active_element());

            let current_idx = active.and_then(|active| {
                elements.iter().position(|el| {
                    let el_ref: &web_sys::Element = el.as_ref();
                    *el_ref == active
                })
            });

            match (direction, current_idx) {
                (FocusDirection::Next, Some(idx)) if idx + 1 < elements.len() => {
                    Some(&elements[idx + 1])
                }
                (FocusDirection::Next, Some(_)) => return FocusResult::Overflow,
                (FocusDirection::Previous, Some(idx)) if idx > 0 => {
                    Some(&elements[idx - 1])
                }
                (FocusDirection::Previous, Some(_)) => return FocusResult::Underflow,
                (FocusDirection::Next, None) => elements.first(),
                (FocusDirection::Previous, None) => elements.last(),
                _ => unreachable!(),
            }
        }
    };

    if let Some(el) = target {
        let _ = el.focus();
        FocusResult::Success
    } else {
        FocusResult::Error
    }
}

fn is_hidden(el: &web_sys::HtmlElement) -> bool {
    el.hidden()
        || el
            .get_attribute("aria-hidden")
            .is_some_and(|v| v == "true")
}
