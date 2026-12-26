use super::*;
pub(super) fn checksums(
    path: &Path,
) -> Result<std::collections::BTreeMap<String, String>, NativeError> {
    let mut files = std::collections::BTreeMap::new();
    for suffix in SIDECAR_SUFFIXES {
        files.insert(
            suffix.to_string(),
            sha256_file(&sidecar_path(path, suffix))?,
        );
    }
    Ok(files)
}
