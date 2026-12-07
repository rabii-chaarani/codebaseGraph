use super::super::super::super::StagingIssue;
use super::ValidationIssue;
use std::io;

pub(super) fn validation(e: StagingIssue) -> ValidationIssue {
    match e {
        StagingIssue::Resource(e) => ValidationIssue::Resource(e),
        StagingIssue::Io(e) => ValidationIssue::Io(e),
        StagingIssue::Cancelled => ValidationIssue::Io(io::ErrorKind::Interrupted),
        _ => ValidationIssue::Schema,
    }
}
