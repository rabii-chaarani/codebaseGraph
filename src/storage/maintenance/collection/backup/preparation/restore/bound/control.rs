use crate::storage::maintenance::collection::backup::{
    boxed_restore_control, changed, verify_backup_prefix, FixedControlError, MemoryBox,
    PreparedCanonical, PreparedPrivateMetadata, RestoreControl,
};

use super::Request;

pub(super) fn read(
    request: &Request<'_>,
    ready: &PreparedCanonical,
    metadata: &PreparedPrivateMetadata,
) -> Result<MemoryBox<RestoreControl>, FixedControlError> {
    let payload = metadata.payload().ok_or_else(changed)?;
    let control = boxed_restore_control(payload, request.memory)?;
    if control.record.root != ready.origin_scope().root || control.association == [0; 32] {
        return Err(changed());
    }
    verify_backup_prefix(metadata, &control, request.memory, request.cancel)?;
    Ok(control)
}
