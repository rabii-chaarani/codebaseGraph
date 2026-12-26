use std::fs::File;
use {
    crate::storage::locks::read_coordination_incarnation, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlProblem,
};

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
