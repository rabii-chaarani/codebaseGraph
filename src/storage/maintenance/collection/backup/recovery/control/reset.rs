use crate::storage::maintenance::collection::backup::{
    changed, CleanupMemory, FixedControlError, PreparedPrivateMetadata, RestoreControl,
    SAVED_CURSOR_BYTES,
};

use super::super::prefix::verify_backup_prefix;

pub(super) fn from_old_control(
    metadata: &PreparedPrivateMetadata,
    replacement: &[u8],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<u64>, FixedControlError> {
    if replacement.len() != SAVED_CURSOR_BYTES {
        return Ok(None);
    }
    let current = RestoreControl::decode(metadata.payload().ok_or_else(changed)?)?;
    if current.record.stage != 4 {
        return Err(changed());
    }
    verify_backup_prefix(metadata, &current, memory, cancel)
}
