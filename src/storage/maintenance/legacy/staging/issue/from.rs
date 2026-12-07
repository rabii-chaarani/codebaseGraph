use super::{io, ResourceLimit, StagingIssue};
use crate::storage::maintenance::collection::json::JsonFailure;
use crate::storage::maintenance::inspection::validation::ValidationIssue;

impl From<ResourceLimit> for StagingIssue {
    fn from(e: ResourceLimit) -> Self {
        Self::Resource(e)
    }
}
impl From<io::Error> for StagingIssue {
    fn from(e: io::Error) -> Self {
        Self::Io(e.kind())
    }
}
impl From<JsonFailure> for StagingIssue {
    fn from(e: JsonFailure) -> Self {
        match e {
            JsonFailure::Resource(e) => Self::Resource(e),
            JsonFailure::Io(e) => Self::Io(e),
            _ => Self::Unknown,
        }
    }
}
impl From<ValidationIssue> for StagingIssue {
    fn from(e: ValidationIssue) -> Self {
        match e {
            ValidationIssue::Resource(e) => Self::Resource(e),
            ValidationIssue::Io(e) => Self::Io(e),
            _ => Self::Unknown,
        }
    }
}
