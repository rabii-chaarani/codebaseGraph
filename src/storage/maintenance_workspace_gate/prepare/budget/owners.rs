use crate::storage::locks::{FixedControlError, FixedControlScratch};
use crate::storage::maintenance_admission::{
    prepare_scoped_invalidation, PreparedScopedInvalidation,
};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_ownership::ReferenceDomain;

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
