use super::super::super::LegacySourceOwner;
use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, FixedLockedFile, LockMode, RootedDirectory,
};
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::GATE,
    crate::storage::maintenance::legacy::guard::STATE,
};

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
