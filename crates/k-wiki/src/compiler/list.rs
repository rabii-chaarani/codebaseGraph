use super::*;
pub(super) fn parse_list_item(lines: &[&str], start: usize) -> Option<(u32, String, usize)> {
    let line = lines.get(start)?.trim_end();
    let (number, content) = parse_list_marker(line.trim_start())?;
    let mut parts = vec![content.trim().to_string()];
    let mut consumed = 1usize;

    while let Some(next) = lines.get(start + consumed) {
        let trimmed = next.trim_end();
        if trimmed.trim().is_empty() {
            break;
        }
        if parse_heading_line(trimmed.trim()).is_some()
            || parse_list_marker(trimmed.trim_start()).is_some()
        {
            break;
        }
        if next.starts_with(' ') || next.starts_with('\t') {
            parts.push(trimmed.trim().to_string());
            consumed += 1;
            continue;
        }
        break;
    }

    Some((number, parts.join(" "), consumed))
}
