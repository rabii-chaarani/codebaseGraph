use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::{io, CandidateError};
use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope;
use std::path::Path;

pub(super) fn open(
    location: &Path,
    scope: WorkspaceOriginScope,
) -> Result<(RootedDirectory, RootedDirectory), CandidateError> {
    let root = RootedDirectory::open_readonly_root(location, scope.root).map_err(io)?;
    let registry = root
        .open_directory_readonly(b".workspace-origins")
        .map_err(io)?;
    if registry.identity() != scope.registry {
        return Err(CandidateError::Stale);
    }
    Ok((root, registry))
}
