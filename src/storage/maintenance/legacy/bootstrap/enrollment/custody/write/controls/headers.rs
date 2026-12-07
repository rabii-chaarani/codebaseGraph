use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, FixedLockedFile, COORDINATION_HEADER_BYTES,
};
use crate::storage::maintenance::legacy::bootstrap::raw_coordination;
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn verify(
    gate: &FixedLockedFile,
    owner: &FixedLockedFile,
    expected: &[[u8; COORDINATION_HEADER_BYTES]; 3],
) -> Result<(), FixedControlError> {
    if raw_coordination(gate.file())? != expected[0]
        || raw_coordination(owner.file())? != expected[1]
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
