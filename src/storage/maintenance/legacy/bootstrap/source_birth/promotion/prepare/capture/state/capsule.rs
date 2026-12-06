use super::{File, FixedControlError, RootedDirectory, SOURCE_CAPSULE_BYTES};
use crate::storage::locks::{created_file_nonce, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::read_creation_capsule,
};

pub(super) fn verify(
    root: &RootedDirectory,
    state: &File,
    job: &[u8; 32],
    image: &[u8; SOURCE_CAPSULE_BYTES],
) -> Result<(), FixedControlError> {
    let actual =
        read_creation_capsule(root, state)?.ok_or_else(|| invalid(Problem::InvalidRecord))?;
    if actual.encode() != *image || created_file_nonce(state)? != Some(*job) {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
