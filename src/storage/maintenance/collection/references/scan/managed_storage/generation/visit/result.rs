use std::io;
use {
    crate::storage::maintenance::collection::references::ArtifactReferences,
    crate::storage::maintenance::collection::references::ReferenceIssue,
};

pub(in crate::storage::maintenance::collection::references::scan::managed_storage::generation) fn accumulate(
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
