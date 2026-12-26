use crate::storage::{
    inventory::MaintenanceTarget,
    layout::generation::identifier::valid as valid_generation_id,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            generation_gate::receipts::origin::count::PAYLOADS,
            generations::{error::GenerationError, leaf::model::PreparedGeneration},
            ownership::{ReferenceDomain, ReferenceEpoch},
        },
    },
};

mod prepare;

/// Validate one exact selected payload, after fair metadata discovery selected
/// this category. Other cohort leaves get fixed producer-bound stamp checks.
#[inline(never)]
pub(crate) fn prepare_exact_generation(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    generation_id: &[u8],
    selected: u8,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedGeneration>, GenerationError> {
    if cancel() {
        return Err(GenerationError::Cancelled);
    }
    if !valid_generation_id(generation_id) || usize::from(selected) >= PAYLOADS {
        return Err(GenerationError::Unknown);
    }
    Ok(prepare::observe(
        target,
        domain,
        expected.counter(),
        generation_id,
        usize::from(selected),
        memory,
        cancel,
    )?)
}
