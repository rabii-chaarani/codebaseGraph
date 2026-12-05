use super::super::super::super::super::locks::{
    read_coordination_incarnation, FixedControlError, FixedControlProblem,
};
use std::fs::File;

pub(super) fn matches(
    gate: &File,
    owner: &File,
    gate_nonce: [u8; 32],
    owner_nonce: [u8; 32],
) -> Result<bool, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    Ok(
        read_coordination_incarnation(gate).map_err(|_| invalid())? == Some(gate_nonce)
            && read_coordination_incarnation(owner).map_err(|_| invalid())? == Some(owner_nonce),
    )
}
