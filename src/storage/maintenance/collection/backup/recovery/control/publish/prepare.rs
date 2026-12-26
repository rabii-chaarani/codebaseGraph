use crate::storage::maintenance::collection::backup::{
    admission, changed, CleanupMemory, FixedControlError, MemoryBox, PreparedControlUpdate,
    PreparedPrivateMetadata,
};

#[inline(never)]
pub(super) fn boxed_backup_control(
    metadata: &PreparedPrivateMetadata,
    control: &[u8],
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedControlUpdate>, FixedControlError> {
    let update = admission::prepare_metadata_control(
        &metadata.origin_scope(),
        metadata.committed().ok_or_else(changed)?,
        control,
        memory,
    )?;
    MemoryBox::new(update, memory).map_err(FixedControlError::Resource)
}
