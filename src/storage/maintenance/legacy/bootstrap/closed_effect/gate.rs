use crate::storage::{
    locks::{
        open_fixed_control, FixedControlError, FixedControlKind as Kind,
        FixedControlProblem as Problem, FixedControlScratch, FixedLockedFile, LockMode,
    },
    maintenance::legacy::guard::invalid,
};
use std::path::Path;

pub(super) fn exclusive(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<FixedLockedFile, FixedControlError> {
    let file = open_fixed_control(path, Kind::File, true, scratch)?;
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?.ok_or_else(|| invalid(Problem::Busy))
}
