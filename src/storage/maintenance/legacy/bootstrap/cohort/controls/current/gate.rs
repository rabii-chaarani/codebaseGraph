use crate::storage::locks::{
    try_open_existing_locked, FixedControlError, FixedControlProblem as Problem, LockMode,
    LockedFile,
};
use std::path::Path;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::ADMIN_GATE,
};

pub(super) fn lock(root: &Path) -> Result<LockedFile, FixedControlError> {
    try_open_existing_locked(
        &root.join(std::str::from_utf8(ADMIN_GATE).unwrap()),
        LockMode::Shared,
    )
    .map_err(|_| invalid(Problem::Changed))?
    .ok_or_else(|| invalid(Problem::Busy))
}
