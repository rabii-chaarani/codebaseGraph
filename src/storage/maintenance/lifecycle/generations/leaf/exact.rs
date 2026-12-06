use crate::storage::inventory::MaintenanceTarget;
use crate::storage::layout::generation::identifier::valid as valid_generation_id;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::count::PAYLOADS;
use crate::storage::maintenance::lifecycle::generations::error::GenerationError;
use crate::storage::maintenance::lifecycle::generations::leaf::model::PreparedGeneration;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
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
