pub(super) fn parse_heading_line(line: &str) -> Option<(usize, &str)> {
    let hashes = line.chars().take_while(|ch| *ch == '#').count();
    if hashes == 0 {
        return None;
    }
    let text = line.get(hashes..)?.trim();
    if text.is_empty() {
        None
    } else {
        Some((hashes, text))
    }
}
