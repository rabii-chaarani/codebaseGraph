pub(in crate::ci) fn single_record<'a>(
    bytes: &'a [u8],
    label: &str,
    relative: &str,
) -> Result<(&'a str, &'a str), String> {
    let mut records = bytes
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty());
    let missing = || format!("{label} is missing or ambiguous: {relative}");
    let record = records.next().ok_or_else(missing)?;
    if records.next().is_some() {
        return Err(missing());
    }
    std::str::from_utf8(record)
        .ok()
        .and_then(|text| text.split_once('\t'))
        .ok_or_else(|| format!("{label} is invalid: {relative}"))
}

pub(super) fn verify(
    bytes: &[u8],
    relative: &str,
    label: &str,
    fields: [&str; 3],
    mismatch: &str,
) -> Result<(), String> {
    let (metadata, path) = single_record(bytes, label, relative)?;
    if path != relative || !metadata.split_ascii_whitespace().eq(fields) {
        return Err(format!("{mismatch}: {relative}"));
    }
    Ok(())
}
