use crate::storage::{locks, maintenance::legacy::guard::invalid};
use std::{fs::File, path::Path};

pub(super) fn open(
    path: &Path,
    scratch: &mut locks::FixedControlScratch,
) -> Result<locks::FixedLockedFile, locks::FixedControlError> {
    let file = locks::open_fixed_control(path, locks::FixedControlKind::File, true, scratch)?;
    lock(file)
}

pub(super) fn lock(file: File) -> Result<locks::FixedLockedFile, locks::FixedControlError> {
    locks::FixedLockedFile::try_lock(file, locks::LockMode::Exclusive)?
        .ok_or_else(|| invalid(locks::FixedControlProblem::Busy))
}
