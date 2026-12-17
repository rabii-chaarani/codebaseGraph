pub(in crate::ci) fn assignment(line: &str, offset: usize) -> Option<(&str, &str, usize)> {
    let (key, _) = line.split_once('=')?;
    let key = key.trim();
    if key.is_empty() || key.starts_with('#') {
        return None;
    }
    let equals = line.find('=')?;
    let value_leading = line[equals + 1..].len() - line[equals + 1..].trim_start().len();
    Some((
        key,
        line[equals + 1..].trim(),
        offset + equals + 1 + value_leading,
    ))
}
