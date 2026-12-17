use super::*;
pub(super) fn list(root: &std::path::Path) -> Result<Vec<String>, NativeError> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    ensure_artifact_root(root)?;

    let mut keys = Vec::new();
    for prefix_entry in fs::read_dir(root)? {
        let entry = prefix_entry?;
        if directory(&entry)? {
            super::prefix::collect(entry, &mut keys)?;
        }
    }
    keys.sort();
    Ok(keys)
}
