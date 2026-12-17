use super::snippet::escape_html;
use super::*;
pub(super) fn highlight_match(
    value: &str,
    normalized_query: &str,
    tokens: &[String],
) -> Option<String> {
    let lower = value.to_ascii_lowercase();
    let (position, length) = std::iter::once(normalized_query)
        .chain(tokens.iter().map(String::as_str))
        .filter_map(|term| lower.find(term).map(|pos| (pos, term.len())))
        .min_by_key(|(pos, _)| *pos)?;
    let mut start = position.saturating_sub(SNIPPET_RADIUS);
    let mut end = value.len().min(position + length + SNIPPET_RADIUS);
    while !value.is_char_boundary(start) {
        start -= 1;
    }
    while !value.is_char_boundary(end) {
        end += 1;
    }
    let prefix = escape_html(&value[start..position]);
    let matched = escape_html(&value[position..position + length]);
    let suffix = escape_html(&value[position + length..end]);

    Some(format!("{prefix}<mark>{matched}</mark>{suffix}"))
}
