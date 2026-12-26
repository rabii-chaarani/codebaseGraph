use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::association::LegacyIssue;

pub(in crate::storage::maintenance::legacy::stream::association) fn association_error(
    error: LegacyIssue,
) -> FixedControlError {
    match error {
        LegacyIssue::Resource(error) => FixedControlError::Resource(error),
        LegacyIssue::Io(error) => FixedControlError::Io(error.into()),
        _ => FixedControlError::Invalid(FixedControlProblem::InvalidRecord),
    }
}
