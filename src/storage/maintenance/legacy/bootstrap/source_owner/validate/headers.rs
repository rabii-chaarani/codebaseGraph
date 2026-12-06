use super::super::super::{raw_coordination, LegacySourceOwner};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem, LockMode};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn verify(owner: &LegacySourceOwner, gate: &File) -> Result<(), FixedControlError> {
    if raw_coordination(gate)? != owner.gate_header
        || raw_coordination(owner.owner.file())? != owner.owner_header
        || owner.owner.mode() != LockMode::Exclusive
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
