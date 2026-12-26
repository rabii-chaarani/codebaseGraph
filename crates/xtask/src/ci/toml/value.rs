use super::Span;

pub(in crate::ci) fn parse_quoted(value: &str, offset: usize) -> Result<(String, Span), ()> {
    if value.contains('#') {
        return Err(());
    }
    let inner = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or(())?;
    if inner.is_empty() || inner.contains(['\\', '"']) {
        return Err(());
    }
    Ok((
        inner.to_string(),
        Span {
            start: offset + 1,
            end: offset + 1 + inner.len(),
        },
    ))
}

pub(super) fn parse_dependency(value: &str, offset: usize) -> Result<(String, Span), ()> {
    let prefix = "{ version = \"";
    let suffix = "\", path = \"../..\" }";
    let version = value
        .strip_prefix(prefix)
        .and_then(|value| value.strip_suffix(suffix))
        .ok_or(())?;
    if version.is_empty() {
        return Err(());
    }
    Ok((
        version.to_string(),
        Span {
            start: offset + prefix.len(),
            end: offset + prefix.len() + version.len(),
        },
    ))
}
