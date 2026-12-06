use super::super::LegacyIssue;
use crate::storage::locks::FixedControlError;

pub(in crate::storage::maintenance::legacy::association) fn fixed(
    e: FixedControlError,
) -> LegacyIssue {
    match e {
        FixedControlError::Resource(r) => LegacyIssue::Resource(r),
        FixedControlError::Io(e) => e.into(),
        _ => LegacyIssue::Changed,
    }
}
