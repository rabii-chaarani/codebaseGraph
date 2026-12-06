use super::{io, ReferenceIssue, ResourceLimit};
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::inspection::validation::ValidationIssue,
};

impl From<ResourceLimit> for ReferenceIssue {
    fn from(e: ResourceLimit) -> Self {
        Self::ResourceLimit(e)
    }
}
impl From<io::Error> for ReferenceIssue {
    fn from(e: io::Error) -> Self {
        Self::Io(e.kind())
    }
}
impl From<JsonFailure> for ReferenceIssue {
    fn from(e: JsonFailure) -> Self {
        match e {
            JsonFailure::Resource(r) => Self::ResourceLimit(r),
            JsonFailure::Io(k) => Self::Io(k),
            _ => Self::Unknown,
        }
    }
}
impl From<ValidationIssue> for ReferenceIssue {
    fn from(e: ValidationIssue) -> Self {
        match e {
            ValidationIssue::Resource(r) => Self::ResourceLimit(r),
            ValidationIssue::Io(k) => Self::Io(k),
            _ => Self::Unknown,
        }
    }
}
