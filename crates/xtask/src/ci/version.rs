pub(super) fn parse_version(value: &str) -> Option<(u64, u64, u64)> {
    let mut parts = value.split('.').map(parse_component);
    let result = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(result)
}

fn parse_component(part: &str) -> Option<u64> {
    if part.len() > 1 && part.starts_with('0') {
        return None;
    }
    part.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| part.parse().ok())
        .flatten()
}
