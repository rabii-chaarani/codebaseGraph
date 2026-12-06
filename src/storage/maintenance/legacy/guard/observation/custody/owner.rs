use super::super::super::source_file::identity;
use std::fs::File;
use {
    crate::storage::locks::read_coordination_incarnation, crate::storage::locks::FileIdentity,
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::RootedDirectory,
};

pub(super) fn verify(
    root: &RootedDirectory,
    owner: &File,
    owner_name: &[u8],
    expected: FileIdentity,
    nonce: [u8; 32],
) -> Result<(), FixedControlError> {
    let named = root.open_metadata_file(owner_name)?;
    if identity(owner)? != expected
        || identity(&named)? != expected
        || read_coordination_incarnation(owner)
            .map_err(|_| FixedControlError::Invalid(FixedControlProblem::InvalidRecord))?
            != Some(nonce)
    {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    Ok(())
}
