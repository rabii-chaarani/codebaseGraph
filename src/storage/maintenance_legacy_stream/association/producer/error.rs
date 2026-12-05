use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_association::LegacyIssue;

pub(in crate::storage::maintenance_legacy_stream::association) fn association_error(
    error: LegacyIssue,
) -> FixedControlError {
    match error {
        LegacyIssue::Resource(error) => FixedControlError::Resource(error),
        LegacyIssue::Io(error) => FixedControlError::Io(error.into()),
        _ => FixedControlError::Invalid(FixedControlProblem::InvalidRecord),
    }
}
