use super::failure::PreparationError;
use crate::storage::{
    inventory::MaintenanceTarget,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            admission::{PreparedScopedInvalidation, PreparedTargetBinding},
            ownership::ReferenceDomain,
        },
    },
};

#[inline(never)]
pub(super) fn boxed_generation_binding(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTargetBinding>, PreparationError> {
    let binding =
        crate::storage::maintenance::lifecycle::admission::prepare_target_binding(target, memory)
            .map_err(PreparationError::Admission)?;
    MemoryBox::new(binding, memory).map_err(|_| PreparationError::Resource)
}
#[inline(never)]
pub(in crate::storage::maintenance::lifecycle::generations) fn boxed_generation_invalidation(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedScopedInvalidation>, PreparationError> {
    let scoped = crate::storage::maintenance::lifecycle::admission::prepare_scoped_invalidation(
        domain, memory,
    )
    .map_err(PreparationError::Admission)?;
    MemoryBox::new(scoped, memory).map_err(|_| PreparationError::Resource)
}
