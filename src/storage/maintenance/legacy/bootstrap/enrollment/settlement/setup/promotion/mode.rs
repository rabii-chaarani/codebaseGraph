use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
};

pub(super) fn verify(
    capsule: &SourceCreationCapsule,
    expected: [u8; 32],
    cohort: bool,
    automatic: bool,
) -> Result<(), FixedControlError> {
    match capsule.mode {
        1 if capsule.permission.confirmation == expected => Ok(()),
        1 => Err(invalid(Problem::Changed)),
        2 if cohort => Ok(()),
        3 if automatic => Ok(()),
        _ => Err(invalid(Problem::InvalidRecord)),
    }
}
