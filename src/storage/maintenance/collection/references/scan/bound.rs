mod directory;
mod file;

pub(super) use self::directory::DirectoryObservation;
pub(super) use self::file::ManifestObservation;

use super::ReferenceIssue;
use crate::storage::locks::FixedControlError;

pub(in crate::storage::maintenance::collection::references) fn control(
    error: FixedControlError,
) -> ReferenceIssue {
    match error {
        FixedControlError::Resource(resource) => ReferenceIssue::ResourceLimit(resource),
        FixedControlError::Io(error) => ReferenceIssue::Io(error.kind()),
        _ => ReferenceIssue::Stale,
    }
}
