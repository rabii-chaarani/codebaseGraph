use super::*;
pub(super) fn copy_if_needed(from: PathBuf, to: PathBuf) -> Result<(), ProjectionStoreError> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(from, to)?;
    Ok(())
}

pub(super) fn read_json_if_exists<T: for<'de> Deserialize<'de>>(
    path: impl AsRef<Path>,
) -> Result<Option<T>, ProjectionStoreError> {
    let path = path.as_ref();
    if !path.exists() {
        return Ok(None);
    }

    let bytes = fs::read(path)?;
    Ok(Some(serde_json::from_slice(&bytes)?))
}
