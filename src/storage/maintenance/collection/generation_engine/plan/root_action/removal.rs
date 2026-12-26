use crate::storage::{
    inventory::MaintenanceTarget,
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            generations::{
                removal::{
                    prepare::prepare_generation_root_removal, PreparedGenerationRootRemoval,
                },
                GENERATION_PROOF_BYTES,
            },
            ownership::ReferenceDomain,
        },
    },
};

use super::super::super::errors::generation::generation_error;

pub(in crate::storage::maintenance::collection::generation_engine::plan) fn observe(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    proof: &[u8; GENERATION_PROOF_BYTES],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedGenerationRootRemoval>, FixedControlError> {
    prepare_generation_root_removal(target, domain, proof, memory, cancel).map_err(generation_error)
}
