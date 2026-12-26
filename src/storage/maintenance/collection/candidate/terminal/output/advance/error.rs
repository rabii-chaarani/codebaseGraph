use super::{Apply, FixedControlError};
use crate::storage::locks::FixedControlProblem;

impl Apply<'_> {
    pub(super) fn invalid() -> FixedControlError {
        FixedControlError::Invalid(FixedControlProblem::Changed)
    }
}
