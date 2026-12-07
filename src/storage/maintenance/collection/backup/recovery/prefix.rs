use crate::storage::maintenance::collection::backup::{
    changed, CleanupMemory, FixedControlError, PreparedPrivateMetadata, RestoreControl,
};

mod digest;
mod length;

pub(in crate::storage::maintenance::collection::backup) use digest::association_prefix_digest;
#[cfg(test)]
pub(in crate::storage::maintenance::collection::backup) use length::retained_prefix_len;

pub(in crate::storage::maintenance::collection::backup) fn verify_backup_prefix(
    metadata: &PreparedPrivateMetadata,
    control: &RestoreControl,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<u64>, FixedControlError> {
    let Some(len) =
        length::retained_prefix_len(control.prefix, control.record.stage, metadata.stream_len())?
    else {
        return Ok(None);
    };
    let prefix = control.prefix.ok_or_else(changed)?;
    if association_prefix_digest(metadata, len, memory, cancel)? != prefix.digest {
        return Err(changed());
    }
    Ok(Some(len))
}
