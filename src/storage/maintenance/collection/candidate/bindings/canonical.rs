use super::super::{admission, CandidateError};
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

#[inline(never)]
pub(in crate::storage::maintenance::collection::candidate) fn boxed_canonical(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<
    MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedCanonical>,
    CandidateError,
> {
    let value = crate::storage::maintenance::lifecycle::admission::prepare_canonical(
        target, domain, expected, memory,
    )
    .map_err(admission)?;
    MemoryBox::new(value, memory).map_err(|_| CandidateError::ResourceLimit)
}
