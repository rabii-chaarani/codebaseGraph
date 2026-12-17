use super::section::is_bare_key;

pub(in crate::ci) fn parse_table(value: &str) -> Option<String> {
    if let Some(name) = value
        .strip_prefix("[[")
        .and_then(|value| value.strip_suffix("]]"))
    {
        if name.is_empty() || !name.bytes().all(is_bare_key) {
            return None;
        }
        return Some(name.to_string());
    }
    let name = value.strip_prefix('[')?.strip_suffix(']')?;
    if name.is_empty()
        || !name.bytes().all(|byte| {
            is_bare_key(byte) || matches!(byte, b'.' | b'\'' | b'(' | b')' | b'=' | b'\"')
        })
    {
        return None;
    }
    Some(name.to_string())
}
