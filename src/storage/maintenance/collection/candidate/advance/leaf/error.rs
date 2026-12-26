use crate::storage::locks::{FixedControlError, FixedControlProblem};

pub(super) fn invalid() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}
