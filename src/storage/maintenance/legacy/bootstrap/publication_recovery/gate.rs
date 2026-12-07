use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedLockedFile, LockMode,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;
use std::path::Path;

pub(super) fn open(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<FixedLockedFile, FixedControlError> {
    let file = open_fixed_control(path, Kind::File, true, scratch)?;
    lock(file)
}

pub(super) fn lock(file: File) -> Result<FixedLockedFile, FixedControlError> {
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?.ok_or_else(|| invalid(Problem::Busy))
}
