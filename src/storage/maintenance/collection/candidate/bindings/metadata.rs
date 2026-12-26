use super::super::{admission, CandidateError};
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};

#[inline(never)]
pub(in crate::storage::maintenance::collection::candidate) fn boxed_metadata(
    target: &MaintenanceTarget,
    scope: &crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<
    MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    CandidateError,
> {
    let value = crate::storage::maintenance::lifecycle::admission::prepare_private_metadata(
        target, scope, memory,
    )
    .map_err(admission)?;
    MemoryBox::new(value, memory).map_err(|_| CandidateError::ResourceLimit)
}
