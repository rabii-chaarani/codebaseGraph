use super::*;
pub(in crate::api::lifecycle::mcp::formats) fn upsert_marked_block(
    existing: &str,
    block: &str,
) -> (String, Option<String>) {
    let Some((start, end, _start_marker, end_marker)) = find_marked_block(existing) else {
        let prefix = existing.trim_end();
        let separator = if prefix.is_empty() { "" } else { "\n\n" };
        return (format!("{prefix}{separator}{block}"), None);
    };
    if end < start {
        let prefix = existing.trim_end();
        let separator = if prefix.is_empty() { "" } else { "\n\n" };
        return (format!("{prefix}{separator}{block}"), None);
    }
    let after_end = end + end_marker.len();
    let previous = existing[start..after_end].trim_end().to_string();
    let text = format!(
        "{}\n\n{}\n\n{}",
        existing[..start].trim_end(),
        block.trim_end(),
        existing[after_end..].trim_start()
    )
    .trim()
    .to_string()
        + "\n";
    (text, Some(previous))
}

pub(in crate::api::lifecycle::mcp::formats) fn remove_marked_block(
    existing: &str,
) -> (String, Option<String>) {
    let Some((start, end, _start_marker, end_marker)) = find_marked_block(existing) else {
        return (existing.to_string(), None);
    };
    if end < start {
        return (existing.to_string(), None);
    }
    let after_end = end + end_marker.len();
    let previous = existing[start..after_end].trim_end().to_string();
    let text = crate::api::lifecycle::without_block(existing, start, after_end);
    (text, Some(previous))
}
