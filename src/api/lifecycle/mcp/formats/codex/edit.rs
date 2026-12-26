use super::section::bounds;
pub(in crate::api::lifecycle::mcp::formats) fn find_toml_block(
    existing: &str,
    server_name: &str,
) -> Option<String> {
    let (lines, start, end) = section(existing, server_name)?;
    Some(lines[start..end].join("\n"))
}
pub(in crate::api::lifecycle::mcp::formats) fn upsert_toml_block(
    existing: &str,
    server_name: &str,
    block: &str,
) -> (String, Option<String>) {
    let Some((lines, start, end)) = section(existing, server_name) else {
        let prefix = existing.trim_end();
        let separator = if prefix.is_empty() { "" } else { "\n\n" };
        return (format!("{prefix}{separator}{block}"), None);
    };
    let (next_lines, previous) = replace_section(lines, start, end, block.trim_end());
    (
        next_lines.join("\n").trim_end().to_string() + "\n",
        Some(previous),
    )
}

pub(in crate::api::lifecycle::mcp::formats) fn remove_toml_block(
    existing: &str,
    server_name: &str,
) -> (String, Option<String>) {
    let Some((lines, start, end)) = section(existing, server_name) else {
        return (existing.to_string(), None);
    };
    let (next_lines, previous) = replace_section(lines, start, end, "");
    let text = next_lines.join("\n").trim().to_string();
    let text = if text.is_empty() {
        String::new()
    } else {
        text + "\n"
    };
    (text, Some(previous))
}

fn replace_section<'a>(
    mut lines: Vec<&'a str>,
    start: usize,
    end: usize,
    block: &'a str,
) -> (Vec<&'a str>, String) {
    let previous = lines[start..end].join("\n").trim_end().to_string();
    lines.splice(start..end, block.lines());
    (lines, previous)
}

fn section<'a>(existing: &'a str, name: &str) -> Option<(Vec<&'a str>, usize, usize)> {
    let lines = existing.lines().collect::<Vec<_>>();
    let (start, end) = bounds(&lines, name)?;
    Some((lines, start, end))
}
