use crate::storage::locks::{FixedControlError, FixedControlProblem};

pub(super) mod candidate;
pub(super) mod generation;

pub(super) fn changed() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}
