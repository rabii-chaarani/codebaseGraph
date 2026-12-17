use std::collections::BTreeSet;

pub(super) fn record<R: std::io::Read>(
    entry: &tar::Entry<R>,
    expected: &BTreeSet<String>,
    actual: &mut BTreeSet<String>,
) -> Result<(), String> {
    if !entry.header().entry_type().is_file() {
        return Err("native archive contains a non-file entry".to_string());
    }
    let path = entry.path().map_err(|error| error.to_string())?;
    let text = path
        .to_str()
        .ok_or_else(|| "native archive contains a non-UTF-8 path".to_string())?;
    if !expected.contains(text) || !actual.insert(text.to_string()) {
        return Err(format!(
            "unexpected or duplicate native archive entry: {text}"
        ));
    }
    Ok(())
}
