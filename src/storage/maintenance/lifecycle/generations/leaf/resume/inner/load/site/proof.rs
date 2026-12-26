use std::path::Path;

use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generations::leaf::failure::SelectionError;
use crate::storage::maintenance::lifecycle::generations::scope::current_origin_scope;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;
use {
    crate::storage::maintenance::lifecycle::generations::proof::decode,
    crate::storage::maintenance::lifecycle::generations::proof::BoundProof,
};

pub(super) fn read<'a>(
    artifacts: &Path,
    bytes: &'a [u8; GENERATION_PROOF_BYTES],
    memory: &CleanupMemory,
) -> Result<BoundProof<'a>, SelectionError> {
    let scope = current_origin_scope(artifacts, memory)?.ok_or(SelectionError::Unknown)?;
    let proof = decode::bound(bytes)?;
    let origin = &proof.records.origin;
    if origin.scope != scope {
        return Err(SelectionError::Changed);
    }
    Ok(proof)
}
