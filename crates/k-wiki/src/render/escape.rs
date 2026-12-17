pub(super) fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub(super) fn escape_attribute(value: &str) -> String {
    escape_html(value)
}

pub(super) fn escape_fragment_identifier(fragment: &str) -> String {
    fragment
        .chars()
        .map(|character| match character {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | ':' | '.' => character.to_string(),
            _ => format!("{:x}", character as u32),
        })
        .collect()
}
