use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_generations::leaf::exact::prepare_exact_generation;
use crate::storage::maintenance_ownership::{ReferenceDomain, ReferenceEpoch};

use super::super::super::errors::generation::generation_error;
use super::super::super::proof::advisory::ExactProof;

pub(super) fn prepare(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    epoch: &ReferenceEpoch,
    generation: &[u8],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<ExactProof, FixedControlError> {
    prepare_exact_generation(target, domain, epoch, generation, 0, memory, cancel)
        .map(ExactProof::new)
        .map_err(generation_error)
}
