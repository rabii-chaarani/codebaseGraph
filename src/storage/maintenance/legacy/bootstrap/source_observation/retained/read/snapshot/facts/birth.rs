use crate::storage::locks::{
    created_file_nonce, FixedControlError, FixedControlProblem as Problem, RootedDirectory,
};
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::read_creation_capsule,
};

pub(super) fn require_pending(
    root: &RootedDirectory,
    state: &File,
) -> Result<(), FixedControlError> {
    if let Some(capsule) = read_creation_capsule(root, state)? {
        if created_file_nonce(state)? == Some(capsule.permission.job) {
            return Ok(());
        }
    }
    Err(invalid(Problem::Busy))
}
