pub(super) fn query_column_label(expression: &str) -> Option<String> {
    let parts = expression.split_whitespace().collect::<Vec<_>>();
    for index in 0..parts.len().saturating_sub(1) {
        if parts[index].eq_ignore_ascii_case("AS") && is_identifier(parts[index + 1]) {
            return Some(parts[index + 1].to_string());
        }
    }
    let label = expression.rsplit('.').next()?.trim();
    if is_identifier(label) {
        Some(label.to_string())
    } else {
        None
    }
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic())
        && chars.all(|character| character == '_' || character.is_ascii_alphanumeric())
}
