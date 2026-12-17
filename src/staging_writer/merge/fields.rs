pub(super) fn merge_string(existing: &mut String, incoming: String) {
    if existing.is_empty() && !incoming.is_empty() {
        *existing = incoming;
    }
}

pub(super) fn merge_optional_string(existing: &mut Option<String>, incoming: Option<String>) {
    if let Some(incoming) = incoming {
        if !incoming.is_empty() && existing.as_ref().is_none_or(|current| current.is_empty()) {
            *existing = Some(incoming);
        }
    }
}

pub(super) fn merge_optional_i64(existing: &mut Option<i64>, incoming: Option<i64>) {
    if existing.is_none() && incoming.is_some() {
        *existing = incoming;
    }
}
