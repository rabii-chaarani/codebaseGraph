use super::section::bounds;
pub(in crate::api::lifecycle::mcp::formats) fn find_toml_block(
    existing: &str,
    server_name: &str,
) -> Option<String> {
    let lines = existing.lines().collect::<Vec<_>>();
    let (start, end) = bounds(&lines, server_name)?;
    Some(lines[start..end].join("\n"))
}
pub(in crate::api::lifecycle::mcp::formats) fn upsert_toml_block(
    existing: &str,
    server_name: &str,
    block: &str,
) -> (String, Option<String>) {
    let lines = existing.lines().collect::<Vec<_>>();
    let Some((start, end)) = bounds(&lines, server_name) else {
        let prefix = existing.trim_end();
        let separator = if prefix.is_empty() { "" } else { "\n\n" };
        return (format!("{prefix}{separator}{block}"), None);
    };
    let previous = lines[start..end].join("\n").trim_end().to_string();
    let mut next_lines = Vec::new();
    next_lines.extend(lines[..start].iter().map(|value| (*value).to_string()));
    next_lines.extend(block.trim_end().lines().map(str::to_string));
    next_lines.extend(lines[end..].iter().map(|value| (*value).to_string()));
    (
        next_lines.join("\n").trim_end().to_string() + "\n",
        Some(previous),
    )
}

pub(in crate::api::lifecycle::mcp::formats) fn remove_toml_block(
    existing: &str,
    server_name: &str,
) -> (String, Option<String>) {
    let lines = existing.lines().collect::<Vec<_>>();
    let Some((start, end)) = bounds(&lines, server_name) else {
        return (existing.to_string(), None);
    };
    let previous = lines[start..end].join("\n").trim_end().to_string();
    let mut next_lines = Vec::new();
    next_lines.extend(lines[..start].iter().map(|value| (*value).to_string()));
    next_lines.extend(lines[end..].iter().map(|value| (*value).to_string()));
    let text = next_lines.join("\n").trim().to_string();
    let text = if text.is_empty() {
        String::new()
    } else {
        text + "\n"
    };
    (text, Some(previous))
}
