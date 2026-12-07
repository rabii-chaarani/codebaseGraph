use super::super::super::addresses::GATE;
use std::fs::File;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::FixedLockedFile, crate::storage::locks::LockMode,
    crate::storage::locks::RootedDirectory,
};

pub(in crate::storage::maintenance::legacy::guard::reactivate) fn gate(
    root: &RootedDirectory,
) -> Result<FixedLockedFile, FixedControlError> {
    lock_exclusive(root.open_existing(GATE)?)
}

pub(super) fn lock_exclusive(file: File) -> Result<FixedLockedFile, FixedControlError> {
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or(FixedControlError::Invalid(FixedControlProblem::Busy))
}
