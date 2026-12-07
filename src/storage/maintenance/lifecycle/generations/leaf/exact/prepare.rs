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

pub(super) fn observe(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    epoch: u64,
    generation: &[u8],
    selected: usize,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedGeneration>, SelectionError> {
    let mut prepared = common(target, domain, memory)?;
    let site = site::observe(&prepared.storage, &prepared.artifacts, generation, memory)?;
    let selection = inventory::capture(&site, selected, epoch, memory, cancel)?;
    if !site.current_unchanged()?
        || !prepared
            .binding
            .is_current()
            .map_err(SelectionError::Admission)?
    {
        return Err(SelectionError::Changed);
    }
    Ok(PreparedGeneration::allocate(
        domain, prepared, selection, memory,
    )?)
}
