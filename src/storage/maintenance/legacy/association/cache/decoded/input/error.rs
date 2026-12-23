use super::*;
use crate::storage::maintenance::collection::budget::ResourceLimit;
// Carry the complete source error through Read without triggering implicit
// Interrupted retries or treating failed I/O as a malformed frame.
#[derive(Debug)]
struct Failure(ValidationIssue);
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl std::error::Error for Failure {}
pub(super) fn failure(issue: ValidationIssue) -> io::Error {
    io::Error::other(Failure(issue))
}
pub(in crate::storage::maintenance::legacy::association::cache::decoded) fn issue(
    e: io::Error,
) -> ValidationIssue {
    if let Some(source) = e.get_ref().and_then(|e| e.downcast_ref::<Failure>()) {
        return source.0;
    }
    if e.kind() == io::ErrorKind::OutOfMemory {
        return ResourceLimit::AllocationFailed.into();
    }
    ValidationIssue::Schema
}
