use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_generation_gate::Origin;
use crate::storage::maintenance_generations::GENERATION_PROOF_BYTES;

mod binding;
mod image;

pub(super) use binding::decode_bound_origin;
pub(super) use image::read_proof;

pub(super) fn proof_origin(
    proof: &[u8; GENERATION_PROOF_BYTES],
) -> Result<Origin, FixedControlError> {
    Origin::decode(proof[32..2080].try_into().unwrap()).ok_or_else(invalid_proof)
}

fn invalid_proof() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}
