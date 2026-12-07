use super::input::Request;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::lifecycle::generations::leaf::failure::SelectionError;
use crate::storage::maintenance::lifecycle::generations::leaf::model::PreparedGeneration;
use crate::storage::maintenance::lifecycle::generations::preparation::common;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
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
