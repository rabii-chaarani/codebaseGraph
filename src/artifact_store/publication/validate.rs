use super::*;

pub(super) fn matches(key: &str, stored: Option<&str>) -> bool {
    stored == Some(key)
}
pub(super) fn partition(artifact_key: &str, partition: &GraphPartition) -> Result<(), NativeError> {
    partition
        .validate_raw_rows()
        .map_err(NativeError::InvalidInput)?;
    if !matches(artifact_key, partition.entry.artifact_key.as_deref()) {
        return Err(NativeError::InvalidInput(format!(
            "partition artifact key does not match store key for {}",
            partition.entry.path
        )));
    }
    Ok(())
}
