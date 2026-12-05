use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_generations::preparation::{common, target::Preparation};
use crate::storage::maintenance_generations::proof::BoundProof;
use crate::storage::maintenance_generations::removal::prepare::failure::RootPreparationError;
use crate::storage::maintenance_generations::scope::current_origin_scope;
use crate::storage::maintenance_ownership::ReferenceDomain;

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
