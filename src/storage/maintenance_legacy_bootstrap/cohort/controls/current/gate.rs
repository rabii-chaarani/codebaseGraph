use crate::storage::locks::{
    try_open_existing_locked, FixedControlError, FixedControlProblem as Problem, LockMode,
    LockedFile,
};
use crate::storage::maintenance_legacy_guard::{invalid, ADMIN_GATE};
use std::path::Path;

pub(super) fn lock(root: &Path) -> Result<LockedFile, FixedControlError> {
    try_open_existing_locked(
        &root.join(std::str::from_utf8(ADMIN_GATE).unwrap()),
        LockMode::Shared,
    )
    .map_err(|_| invalid(Problem::Changed))?
    .ok_or_else(|| invalid(Problem::Busy))
}
