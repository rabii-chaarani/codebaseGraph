use super::*;
pub(super) fn write_json_atomically<T: Serialize>(
    path: impl AsRef<Path>,
    value: &T,
) -> Result<(), ProjectionStoreError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp_path = path.with_extension("tmp");
    fs::write(&temp_path, stable_json_bytes(value)?)?;
    fs::rename(temp_path, path)?;
    Ok(())
}
