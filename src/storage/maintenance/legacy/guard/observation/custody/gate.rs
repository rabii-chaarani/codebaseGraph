use std::fs::File;
use {
    crate::storage::locks::read_coordination_incarnation, crate::storage::locks::FileIdentity,
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::RootedDirectory,
};

pub(super) fn verify(
    root: &RootedDirectory,
    gate: &File,
    gate_id: FileIdentity,
    state_id: FileIdentity,
    expected_ids: [FileIdentity; 3],
    expected_nonce: [u8; 32],
) -> Result<(), FixedControlError> {
    if [root.identity(), gate_id, state_id] != expected_ids
        || read_coordination_incarnation(gate)
            .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?
            != Some(expected_nonce)
    {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    Ok(())
}
