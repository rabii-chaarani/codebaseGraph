pub(super) fn parse_list_marker(line: &str) -> Option<(u32, &str)> {
    if let Some(rest) = line.strip_prefix("- ") {
        return Some((1, rest));
    }

    if let Some(rest) = line.strip_prefix("* ") {
        return Some((1, rest));
    }

    let marker = line
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>();
    if marker.is_empty() {
        return None;
    }

    let rest = line.get(marker.len()..)?;
    let rest = rest.strip_prefix(". ")?;
    Some((marker.parse().ok()?, rest))
}
