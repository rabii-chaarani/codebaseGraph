use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::model::Origin;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;

pub(super) mod advisory;
mod image;

pub(super) use image::read_proof;

pub(super) fn proof_origin(
    proof: &[u8; GENERATION_PROOF_BYTES],
) -> Result<Origin, FixedControlError> {
    Origin::decode(proof[32..2080].try_into().unwrap()).ok_or_else(invalid_proof)
}

fn invalid_proof() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}

pub(super) fn decode_bound_origin(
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
