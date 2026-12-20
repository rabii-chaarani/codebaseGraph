use crate::storage::{
    inventory::MaintenanceTarget,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            generations::{leaf, preparation::common},
            ownership::ReferenceDomain,
        },
    },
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
) -> Result<MemoryBox<leaf::model::PreparedGeneration>, leaf::failure::SelectionError> {
    let mut prepared = common(target, domain, memory)?;
    let site = site::observe(&prepared.storage, &prepared.artifacts, generation, memory)?;
    let selection = inventory::capture(&site, selected, epoch, memory, cancel)?;
    if !site.current_unchanged()?
        || !prepared
            .binding
            .is_current()
            .map_err(leaf::failure::SelectionError::Admission)?
    {
        return Err(leaf::failure::SelectionError::Changed);
    }
    Ok(leaf::model::PreparedGeneration::allocate(
        domain, prepared, selection, memory,
    )?)
}
