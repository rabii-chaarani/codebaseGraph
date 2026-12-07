use crate::storage::maintenance::collection::backup::{
    BackupIssue, FixedControlError, FixedControlProblem,
};

use std::io;

impl From<io::Error> for BackupIssue {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

pub(super) fn changed() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}
pub(super) fn fixed_issue(e: BackupIssue) -> FixedControlError {
    match e {
        BackupIssue::ResourceLimit => FixedControlError::Resource(
            crate::storage::maintenance::collection::budget::ResourceLimit::CeilingExceeded,
        ),
        BackupIssue::Io(kind) => std::io::Error::from(kind).into(),
        _ => changed(),
    }
}
