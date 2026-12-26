pub(super) fn read<'a>(lines: &[&'a str], index: &mut usize) -> Result<Option<&'a str>, String> {
    let mut platform = None;
    let mut minimum = None;
    while *index < lines.len() && !lines[*index].trim_start().starts_with("cmd ") {
        let line = lines[*index].trim();
        if let Some(value) = line.strip_prefix("platform ") {
            platform = Some(value);
        } else if let Some(value) = line.strip_prefix("minos ") {
            minimum = Some(value);
        }
        *index += 1;
    }
    if matches!(platform, Some("MACOS" | "1")) {
        return minimum
            .map(Some)
            .ok_or_else(|| "LC_BUILD_VERSION for macOS has no minos value".to_string());
    }
    Ok(None)
}
