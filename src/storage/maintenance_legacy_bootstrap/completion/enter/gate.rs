use super::super::super::LegacySourceOwner;
use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, FixedLockedFile, LockMode, RootedDirectory,
};
use crate::storage::maintenance_legacy_guard::{invalid, GATE, STATE};
use std::fs::File;

pub(super) fn checked(
    root: &RootedDirectory,
    owner: &LegacySourceOwner,
) -> Result<(FixedLockedFile, File), FixedControlError> {
    let gate = FixedLockedFile::try_lock(root.open_existing(GATE)?, LockMode::Exclusive)?
        .ok_or_else(|| invalid(Problem::Busy))?;
    let state = root.open_existing(STATE)?;
    owner.matches_current_files(root, gate.file(), &state)?;
    Ok((gate, state))
}
