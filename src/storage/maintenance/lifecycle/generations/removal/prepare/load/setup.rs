use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generations::proof::BoundProof;
use crate::storage::maintenance::lifecycle::generations::removal::prepare::failure::RootPreparationError;
use crate::storage::maintenance::lifecycle::generations::scope::current_origin_scope;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::lifecycle::generations::preparation::common,
    crate::storage::maintenance::lifecycle::generations::preparation::target::Preparation,
};

pub(super) fn verify(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    bound: &BoundProof<'_>,
    memory: &CleanupMemory,
) -> Result<Preparation, RootPreparationError> {
    let prepared = common(target, domain, memory)?;
    if bound.records.origin.scope
        != current_origin_scope(&prepared.artifacts, memory)?
            .ok_or(RootPreparationError::Untracked)?
    {
        return Err(RootPreparationError::Changed);
    }
    Ok(prepared)
}
