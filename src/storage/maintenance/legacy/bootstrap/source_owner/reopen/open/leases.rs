use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedLockedFile, LockMode,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;
use std::path::Path;

pub(super) fn acquire(
    paths: [&Path; 3],
    scratch: &mut FixedControlScratch,
) -> Result<(FixedLockedFile, FixedLockedFile, File), FixedControlError> {
    let gate = lock(paths[0], false, LockMode::Shared, scratch)?;
    let owner = lock(paths[2], true, LockMode::Exclusive, scratch)?;
    let state = open_fixed_control(paths[1], Kind::File, false, scratch)?;
    Ok((gate, owner, state))
}

fn lock(
    path: &Path,
    write: bool,
    mode: LockMode,
    scratch: &mut FixedControlScratch,
) -> Result<FixedLockedFile, FixedControlError> {
    let file = open_fixed_control(path, Kind::File, write, scratch)?;
    FixedLockedFile::try_lock(file, mode)?.ok_or_else(|| invalid(Problem::Busy))
}
