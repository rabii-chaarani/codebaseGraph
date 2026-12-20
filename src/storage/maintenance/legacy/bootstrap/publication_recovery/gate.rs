use crate::storage::{
    locks::{
        open_fixed_control, FixedControlError as Error, FixedControlKind as Kind,
        FixedControlProblem as Problem, FixedControlScratch, FixedLockedFile, LockMode,
    },
    maintenance::legacy::guard::invalid,
};
use std::{fs::File, path::Path};

pub(super) fn open(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<FixedLockedFile, Error> {
    let file = open_fixed_control(path, Kind::File, true, scratch)?;
    lock(file)
}

pub(super) fn lock(file: File) -> Result<FixedLockedFile, Error> {
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?.ok_or_else(|| invalid(Problem::Busy))
}
