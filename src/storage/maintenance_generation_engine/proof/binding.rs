use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_generation_gate::Origin;
use crate::storage::maintenance_generations::GENERATION_PROOF_BYTES;

use super::{invalid_proof, proof_origin};

pub(in crate::storage::maintenance_generation_engine) fn decode_bound_origin(
    proof: &[u8; GENERATION_PROOF_BYTES],
    generation: &[u8; 128],
    generation_len: u8,
    source_epoch: u64,
) -> Result<Origin, FixedControlError> {
    let origin = proof_origin(proof)?;
    if &origin.generation != generation
        || origin.generation_len != generation_len
        || u64::from_le_bytes(proof[8..16].try_into().unwrap()) != source_epoch
    {
        return Err(invalid_proof());
    }
    Ok(origin)
}
