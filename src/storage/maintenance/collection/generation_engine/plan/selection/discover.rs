use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::{CursorAddress, MaintenanceCursor, WorkCategory};
use {
    crate::storage::maintenance::lifecycle::generations::discovery::discover_generations,
    crate::storage::maintenance::lifecycle::generations::discovery::report::GenerationReport,
};

use super::super::super::errors::generation::generation_error;
use super::GenerationPreparationState;

pub(super) fn pick(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    cursor: &MaintenanceCursor,
    state: &mut GenerationPreparationState,
) -> Result<Option<(CursorAddress, GenerationReport)>, FixedControlError> {
    let mut selection = cursor.selection();
    let observed = discover_generations(target, memory, cancel, &mut |id| {
        let mut address = [0; 128];
        address[..id.len()].copy_from_slice(id);
        selection.observe(WorkCategory::Generation, CursorAddress(address));
        Ok(())
    })
    .map_err(generation_error)?;
    state.record_generations(&observed);
    Ok(selection.selected().map(|(_, address)| (address, observed)))
}
