use super::{ArtifactReferences, ReferenceIssue};
use crate::storage::locks::RootedDirectory;
use std::io;

pub(super) fn observe(
    runs: &RootedDirectory,
    buffer: &mut [u8; 4096],
    cancel: &dyn Fn() -> bool,
    result: &mut ArtifactReferences,
) -> Result<(), ReferenceIssue> {
    runs.visit_entries(buffer, &mut |_| {
        if cancel() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        result.complete = false;
        Ok(())
    })
    .map_err(|error| {
        if cancel() {
            ReferenceIssue::Cancelled
        } else {
            error.into()
        }
    })
}
