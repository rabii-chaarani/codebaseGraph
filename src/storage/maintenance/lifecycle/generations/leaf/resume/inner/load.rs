use super::input::Request;
use crate::storage::{
    inventory::MaintenanceTarget,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            generations::{
                leaf::{failure::SelectionError, model::PreparedGeneration},
                preparation::common,
            },
            ownership::ReferenceDomain,
        },
    },
};

mod inventory;
mod site;

pub(in crate::storage::maintenance::lifecycle::generations::leaf::resume) fn prepare(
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
