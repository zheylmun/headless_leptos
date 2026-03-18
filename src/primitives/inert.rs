use std::collections::HashMap;

pub struct InertGuard {
    inerted_elements: Vec<(web_sys::Element, Option<String>, Option<String>)>,
}

impl InertGuard {
    pub fn new(allowed: &[web_sys::Element]) -> Self {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return Self { inerted_elements: Vec::new() };
        };

        let mut inerted = Vec::new();
        let mut visited = HashMap::new();

        for element in allowed {
            mark_siblings_inert(element, &document, &mut inerted, &mut visited);
        }

        Self { inerted_elements: inerted }
    }
}

impl Drop for InertGuard {
    fn drop(&mut self) {
        for (element, prev_aria_hidden, prev_inert) in &self.inerted_elements {
            match prev_aria_hidden {
                Some(val) => { let _ = element.set_attribute("aria-hidden", val); }
                None => { let _ = element.remove_attribute("aria-hidden"); }
            }
            match prev_inert {
                Some(val) => { let _ = element.set_attribute("inert", val); }
                None => { let _ = element.remove_attribute("inert"); }
            }
        }
    }
}

fn mark_siblings_inert(
    element: &web_sys::Element,
    _document: &web_sys::Document,
    inerted: &mut Vec<(web_sys::Element, Option<String>, Option<String>)>,
    visited: &mut HashMap<String, bool>,
) {
    let mut current: Option<web_sys::Element> = Some(element.clone());

    while let Some(el) = current {
        if let Some(parent) = el.parent_element() {
            let children = parent.children();
            for i in 0..children.length() {
                if let Some(sibling) = children.item(i) {
                    if sibling == el {
                        continue;
                    }

                    let tag = sibling.tag_name().to_uppercase();
                    if tag == "SCRIPT" || tag == "STYLE" {
                        continue;
                    }

                    let key = format!("{:?}", wasm_bindgen::JsValue::from(&sibling));
                    if visited.contains_key(&key) {
                        continue;
                    }
                    visited.insert(key, true);

                    let prev_aria = sibling.get_attribute("aria-hidden");
                    let prev_inert = sibling.get_attribute("inert");

                    let _ = sibling.set_attribute("aria-hidden", "true");
                    let _ = sibling.set_attribute("inert", "");

                    inerted.push((sibling, prev_aria, prev_inert));
                }
            }
            current = Some(parent);
        } else {
            break;
        }
    }
}
