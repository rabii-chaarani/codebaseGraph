use super::super::LegacyIssue;
use crate::storage::maintenance::inspection::validation::ValidationIssue;

impl From<ValidationIssue> for LegacyIssue {
    fn from(e: ValidationIssue) -> Self {
        match e {
            ValidationIssue::Resource(r) => Self::Resource(r),
            ValidationIssue::Cancelled => Self::Cancelled,
            ValidationIssue::Io(k) => Self::Io(k),
            _ => Self::Unknown,
        }
    }
}
pub(in crate::storage::maintenance::legacy::association) fn validation_error(
    e: LegacyIssue,
) -> ValidationIssue {
    match e {
        LegacyIssue::Resource(r) => ValidationIssue::Resource(r),
        LegacyIssue::Cancelled => ValidationIssue::Cancelled,
        LegacyIssue::Io(k) => ValidationIssue::Io(k),
        _ => ValidationIssue::Schema,
    }
}
