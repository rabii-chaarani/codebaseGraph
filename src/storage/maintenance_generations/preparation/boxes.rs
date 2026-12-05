use super::failure::PreparationError;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance_admission::{
    self, PreparedScopedInvalidation, PreparedTargetBinding,
};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_ownership::ReferenceDomain;

#[inline(never)]
pub(super) fn boxed_generation_binding(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedTargetBinding>, PreparationError> {
    let binding = maintenance_admission::prepare_target_binding(target, memory)
        .map_err(PreparationError::Admission)?;
    MemoryBox::new(binding, memory).map_err(|_| PreparationError::Resource)
}
#[inline(never)]
pub(in crate::storage::maintenance_generations) fn boxed_generation_invalidation(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedScopedInvalidation>, PreparationError> {
    let scoped = maintenance_admission::prepare_scoped_invalidation(domain, memory)
        .map_err(PreparationError::Admission)?;
    MemoryBox::new(scoped, memory).map_err(|_| PreparationError::Resource)
}
