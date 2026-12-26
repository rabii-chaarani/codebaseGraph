use super::{FixedControlError, MutationGrant, PreparedTerminalWorkspace};
use crate::storage::locks::{
    open_fixed_control, FixedControlKind, FixedControlProblem, FixedLockedFile, LockMode,
};

pub(in super::super) fn startup_gate(
    prepared: &mut PreparedTerminalWorkspace,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, FixedControlError> {
    grant.take_entry()?;
    let file = open_fixed_control(
        &prepared.gate,
        FixedControlKind::File,
        true,
        &mut prepared.scratch,
    )?;
    prepared.gate_stamp.recheck(&file)?;
    FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or(FixedControlError::Invalid(FixedControlProblem::Busy))
}
