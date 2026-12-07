use crate::storage::locks::{
    self, FixedControlError, FixedControlKind, FixedControlProblem, FixedLockedFile, LockMode,
};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::errors::fixed_invalid;
use super::PreparedWorkspaceRemoval;

pub(super) fn lock(
    prepared: &mut PreparedWorkspaceRemoval,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    grant.take_entry()?;
    let file = locks::open_fixed_control(
        &prepared.paths.gate,
        FixedControlKind::File,
        false,
        &mut prepared.scratch,
    )?;
    prepared.gate_stamp.recheck(&file)?;
    let gate = FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or(FixedControlError::Invalid(FixedControlProblem::Busy))?;
    if !gate.matches_fixed_header(&locks::encode_coordination_incarnation(
        prepared.transport.binding.incarnation,
    ))? {
        return Err(fixed_invalid());
    }
    Ok(gate)
}
