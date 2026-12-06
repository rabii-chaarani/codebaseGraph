use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::lifecycle::generations::proof::BoundProof;
use crate::storage::maintenance::lifecycle::generations::removal::prepare::failure::RootPreparationError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::PreparedGenerationRootRemoval;
use super::allocate;

mod setup;
pub(super) mod site;

pub(super) fn prepare(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    bound: BoundProof<'_>,
    bytes: &[u8],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedGenerationRootRemoval>, RootPreparationError> {
    let mut prepared = setup::verify(target, domain, &bound, memory)?;
    let observed = site::observe(&prepared.storage, &bound)?;
    if !prepared
        .binding
        .is_current()
        .map_err(RootPreparationError::Admission)?
        || cancel()
    {
        return Err(RootPreparationError::Changed);
    }
    allocate::prepared(domain, prepared, observed, bound.records, bytes, memory)
}
