use crate::storage::maintenance_references::{ArtifactReferences, ReferenceIssue};
use std::io;

pub(in crate::storage::maintenance_references::scan::managed_storage::generation) fn accumulate(
    observed: Result<bool, ReferenceIssue>,
    result: &mut ArtifactReferences,
    failure: &mut Option<ReferenceIssue>,
) -> io::Result<()> {
    match observed {
        Ok(hit) => result.referenced |= hit,
        Err(error @ ReferenceIssue::Cancelled) => {
            *failure = Some(error);
            return Err(io::ErrorKind::Interrupted.into());
        }
        Err(error @ ReferenceIssue::ResourceLimit(_)) => {
            *failure = Some(error);
            return Err(io::ErrorKind::OutOfMemory.into());
        }
        Err(_) => result.complete = false,
    }
    Ok(())
}
