use crate::storage::locks::{
    created_file_nonce, FixedControlError, FixedControlProblem as Problem, RootedDirectory,
};
use crate::storage::maintenance_legacy_guard::{invalid, read_creation_capsule};
use std::fs::File;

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
