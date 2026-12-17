pub(super) fn flagged(entry: &[u8]) -> Result<Option<&str>, String> {
    let Some((&tag, rest)) = entry.split_first() else {
        return Err("source checkout index listing is invalid".to_string());
    };
    let Some(path_bytes) = rest.strip_prefix(b" ") else {
        return Err("source checkout index listing is invalid".to_string());
    };
    if tag == b'S' || tag.is_ascii_lowercase() {
        let relative = std::str::from_utf8(path_bytes)
            .map_err(|_| "flagged tracked path is not valid UTF-8".to_string())?;
        Ok(Some(relative))
    } else {
        Ok(None)
    }
}
