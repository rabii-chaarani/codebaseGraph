use crate::storage::locks::{
    self, FixedControlError, FixedControlProblem, FixedLockedFile, LockMode, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::super::errors::fixed_invalid;
use super::super::super::super::names::NAMES;
use super::PreparedWorkspaceRemoval;

pub(super) fn lock(
    prepared: &PreparedWorkspaceRemoval,
    root: &RootedDirectory,
    index: usize,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    grant.take_entry()?;
    let file = root.open_existing(NAMES[index])?;
    prepared.observed[index]
        .ok_or_else(fixed_invalid)?
        .recheck(&file)?;
    let guard = FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or(FixedControlError::Invalid(FixedControlProblem::Busy))?;
    if matches!(index, 1 | 2)
        && !guard
            .matches_fixed_header(&locks::encode_coordination_incarnation(prepared.spec.nonce))?
    {
        return Err(fixed_invalid());
    }
    Ok(guard)
}
