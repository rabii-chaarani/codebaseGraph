pub(super) fn read<'a>(lines: &[&'a str], index: &mut usize) -> Option<&'a str> {
    while *index < lines.len() && !lines[*index].trim_start().starts_with("cmd ") {
        if let Some(value) = lines[*index].trim().strip_prefix("version ") {
            return Some(value);
        }
        *index += 1;
    }
    None
}
