use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::lifecycle::generations::error::GenerationError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::generations::proof::decode,
    crate::storage::maintenance::lifecycle::generations::proof_header,
    crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES,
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
