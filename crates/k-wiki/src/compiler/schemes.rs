pub(super) fn split_fragment(href: &str) -> (String, Option<&str>) {
    match href.split_once('#') {
        Some((path, fragment)) => (path.to_string(), Some(fragment)),
        None => (href.to_string(), None),
    }
}

pub(super) fn link_scheme(href: &str) -> Option<&str> {
    for (index, ch) in href.char_indices() {
        match ch {
            ':' => return Some(&href[..index]),
            '/' | '#' | '?' => return None,
            ch if ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.') => {}
            _ => return None,
        }
    }
    None
}

pub(super) fn is_safe_external_scheme(scheme: &str) -> bool {
    matches!(
        scheme.to_ascii_lowercase().as_str(),
        "http" | "https" | "mailto" | "tel"
    )
}
