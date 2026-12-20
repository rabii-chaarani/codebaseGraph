use crate::storage::{
    locks::{FixedControlError, FixedControlScratch},
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            admission::{prepare_scoped_invalidation, PreparedScopedInvalidation},
            ownership::ReferenceDomain,
        },
    },
};

#[inline(never)]
pub(super) fn scratch(
    memory: &CleanupMemory,
) -> Result<MemoryBox<FixedControlScratch>, FixedControlError> {
    let scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(FixedControlError::Resource)?,
    )?;
    MemoryBox::new(scratch, memory).map_err(FixedControlError::Resource)
}
#[inline(never)]
pub(super) fn epoch(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedScopedInvalidation>, FixedControlError> {
    let epoch = prepare_scoped_invalidation(domain, memory)?;
    MemoryBox::new(epoch, memory).map_err(FixedControlError::Resource)
}
