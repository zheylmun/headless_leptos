pub fn build_labelledby(ids: &[String]) -> Option<String> {
    if ids.is_empty() { None } else { Some(ids.join(" ")) }
}

pub fn build_describedby(ids: &[String]) -> Option<String> {
    if ids.is_empty() { None } else { Some(ids.join(" ")) }
}
