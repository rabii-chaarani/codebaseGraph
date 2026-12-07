use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use crate::storage::maintenance::lifecycle::generation_gate::wire::fingerprint::digest;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::memory::boxed;
use super::invalid_proof;

pub(in crate::storage::maintenance::collection::generation_engine) fn read_proof(
    metadata: &PreparedPrivateMetadata,
    expected_digest: [u8; 32],
    memory: &CleanupMemory,
) -> Result<MemoryBox<[u8; GENERATION_PROOF_BYTES]>, FixedControlError> {
    if metadata.stream_len() != GENERATION_PROOF_BYTES as u64 {
        return Err(invalid_proof());
    }
    let mut proof = boxed([0; GENERATION_PROOF_BYTES], memory)?;
    metadata.read_stream_exact(0, &mut *proof)?;
    if digest(&*proof) != expected_digest
        || &proof[..8] != b"CGGPR001"
        || digest(&proof[..4064]) != proof[4064..]
    {
        return Err(invalid_proof());
    }
    Ok(proof)
}
