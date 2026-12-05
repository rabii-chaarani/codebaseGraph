use super::super::super::super::locks::{
    FixedControlError, FixedControlProblem, FixedLockedFile, LockMode, RootedDirectory,
};
use super::super::super::addresses::GATE;
use std::fs::File;

pub(in crate::storage::maintenance_legacy_guard::reactivate) fn gate(
    root: &RootedDirectory,
) -> Result<FixedLockedFile, FixedControlError> {
    lock_exclusive(root.open_existing(GATE)?)
}

pub(super) fn lock_exclusive(file: File) -> Result<FixedLockedFile, FixedControlError> {
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or(FixedControlError::Invalid(FixedControlProblem::Busy))
}
