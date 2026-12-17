use super::*;
pub(super) fn collect(
    prefix_entry: fs::DirEntry,
    keys: &mut Vec<String>,
) -> Result<(), NativeError> {
    let prefix_name = prefix_entry.file_name();
    let prefix = prefix_name.to_string_lossy();
    if prefix.starts_with(".tmp-") || !is_valid_artifact_prefix(&prefix) {
        return Ok(());
    }
    for artifact_entry in fs::read_dir(prefix_entry.path())? {
        let artifact_entry = artifact_entry?;
        if !directory(&artifact_entry)? {
            continue;
        }
        let key = artifact_entry.file_name().to_string_lossy().to_string();
        if directory::matches_prefix(&key, &prefix) {
            keys.push(key);
        }
    }

    Ok(())
}
