use crate::storage::locks::{
    try_open_existing_locked, FixedControlError, FixedControlProblem as Problem, LockMode,
    LockedFile,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::Path;

pub(super) fn read(path: &Path) -> Result<LockedFile, FixedControlError> {
    try_open_existing_locked(path, LockMode::Shared)
        .map_err(|_| invalid(Problem::Changed))?
        .ok_or_else(|| invalid(Problem::Busy))
}
