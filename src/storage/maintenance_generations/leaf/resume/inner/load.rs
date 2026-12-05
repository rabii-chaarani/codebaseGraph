use super::input::Request;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_generations::leaf::failure::SelectionError;
use crate::storage::maintenance_generations::leaf::model::PreparedGeneration;
use crate::storage::maintenance_generations::preparation::common;
use crate::storage::maintenance_ownership::ReferenceDomain;

mod inventory;
mod site;

pub(in crate::storage::maintenance_generations::leaf::resume) fn prepare(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    request: Request<'_>,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedGeneration>, SelectionError> {
    if (request.cancel)() {
        return Err(SelectionError::Cancelled);
    }
    if !request.valid() {
        return Err(SelectionError::Unknown);
    }
    let mut prepared = common(target, domain, memory)?;
    let observed = site::observe((&prepared.storage, &prepared.artifacts), &request, memory)?;
    let inventory = inventory::prepare(&observed, &request, memory, &mut prepared.binding)?;
    Ok(PreparedGeneration::allocate(
        domain, prepared, inventory, memory,
    )?)
}
