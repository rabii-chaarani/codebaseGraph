use crate::storage::{
    inventory::MaintenanceTarget,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            generations::{
                error::GenerationError, proof::decode, proof_header, GENERATION_PROOF_BYTES,
            },
            ownership::ReferenceDomain,
        },
    },
};

use super::super::PreparedGenerationRootRemoval;

use super::load;

pub(crate) fn prepare_generation_root_removal(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    proof: &[u8; GENERATION_PROOF_BYTES],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedGenerationRootRemoval>, GenerationError> {
    if cancel() {
        return Err(GenerationError::Cancelled);
    }
    if !proof_header::valid(proof) {
        return Err(GenerationError::Unknown);
    }
    let bound = decode::bound(proof).map_err(|error| match error {
        crate::storage::maintenance::lifecycle::generations::proof::failure::InvalidProof::Unknown => GenerationError::Unknown,
        crate::storage::maintenance::lifecycle::generations::proof::failure::InvalidProof::MismatchedReceipts => GenerationError::Changed,
    })?;
    Ok(load::prepare(target, domain, bound, proof, memory, cancel)?)
}
