use super::{FixedControlError, FixedControlProblem};

impl From<std::io::Error> for FixedControlError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<crate::storage::maintenance::collection::budget::GrantExhausted> for FixedControlError {
    fn from(error: crate::storage::maintenance::collection::budget::GrantExhausted) -> Self {
        Self::Grant(error)
    }
}

impl From<std::io::ErrorKind> for FixedControlError {
    fn from(kind: std::io::ErrorKind) -> Self {
        Self::Io(kind.into())
    }
}

impl From<FixedControlProblem> for FixedControlError {
    fn from(problem: FixedControlProblem) -> Self {
        Self::Invalid(problem)
    }
}
