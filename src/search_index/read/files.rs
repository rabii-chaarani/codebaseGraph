use super::*;

pub(super) fn check(
    database_path: &Path,
    metadata: &SearchBackendMetadata,
    checksums: bool,
) -> Result<(), NativeError> {
    for suffix in SIDECAR_SUFFIXES {
        let expected = metadata
            .files
            .get(suffix)
            .ok_or_else(|| invalid(&format!("search backend metadata is missing {suffix}")))?;
        let path = sidecar_path(database_path, suffix);
        if !path.is_file() {
            return Err(invalid(&format!(
                "search sidecar file is missing: {}",
                path.display()
            )));
        }
        if checksums && sha256_file(&path)? != *expected {
            return Err(invalid(&format!(
                "search sidecar checksum mismatch: {}",
                path.display()
            )));
        }
    }
    Ok(())
}
