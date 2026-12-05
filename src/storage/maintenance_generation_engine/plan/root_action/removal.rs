use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_generations::{
    prepare_generation_root_removal, PreparedGenerationRootRemoval, GENERATION_PROOF_BYTES,
};
use crate::storage::maintenance_ownership::ReferenceDomain;

use super::super::super::errors::generation::generation_error;

pub(in crate::storage::maintenance_generation_engine::plan) fn observe(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    proof: &[u8; GENERATION_PROOF_BYTES],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedGenerationRootRemoval>, FixedControlError> {
    prepare_generation_root_removal(target, domain, proof, memory, cancel).map_err(generation_error)
}
