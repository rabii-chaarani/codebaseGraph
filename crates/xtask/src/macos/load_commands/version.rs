pub(in crate::macos) fn parse_version(value: &str) -> Result<(u32, u32, u32), String> {
    let parts: Vec<&str> = value.split('.').collect();
    if !(2..=3).contains(&parts.len())
        || parts
            .iter()
            .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err(format!("invalid macOS minimum version {value:?}"));
    }
    let major = parts[0]
        .parse()
        .map_err(|_| format!("invalid macOS minimum version {value:?}"))?;
    let minor = parts[1]
        .parse()
        .map_err(|_| format!("invalid macOS minimum version {value:?}"))?;
    let patch = if parts.len() == 3 {
        parts[2]
            .parse()
            .map_err(|_| format!("invalid macOS minimum version {value:?}"))?
    } else {
        0
    };
    Ok((major, minor, patch))
}
