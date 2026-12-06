use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::inspection::projection::project_binding;
use crate::storage::maintenance::lifecycle::generations::error::GenerationError;

use super::report::GenerationReport;

mod budget;
mod failure;
mod managed;
mod walk;

/// Metadata-only fair discovery. IDs are emitted only after exact genuine
/// Origin+FINAL records validate; emission is advisory and owns no authority.
/// No payload hash, native open or exclusive family/generation probe occurs.
pub(crate) fn discover_generations(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    emit: &mut impl FnMut(&[u8]) -> Result<(), GenerationError>,
) -> Result<GenerationReport, GenerationError> {
    if cancel() {
        return Err(GenerationError::Cancelled);
    }
    let _floor = budget::reserve(memory).map_err(|_| GenerationError::ResourceLimit)?;
    let projected = project_binding(target, memory).map_err(|_| GenerationError::Changed)?;
    if projected.direct.is_some() {
        return Ok(GenerationReport {
            #[cfg(test)]
            category_complete: true,
            ..GenerationReport::default()
        });
    }
    Ok(managed::discover(
        target,
        &projected.storage,
        memory,
        cancel,
        emit,
    )?)
}
