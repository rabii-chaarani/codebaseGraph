use crate::storage::maintenance::legacy::association::{
    CleanupMemory, File, FileIdentity, LegacyIssue, Path, RootedDirectory,
};

use crate::storage::locks::FixedControlScratch;

pub(in crate::storage::maintenance::legacy::association::preparation) mod paths;

pub(super) struct BoundDirectories {
    pub(super) repository_identity: FileIdentity,
    _repository: File,
    _artifacts: File,
    _scratch: FixedControlScratch,
}

pub(super) fn bind(
    repository: &Path,
    artifacts: &Path,
    root: &RootedDirectory,
    memory: &CleanupMemory,
) -> Result<BoundDirectories, LegacyIssue> {
    paths::validate_repository(repository)?;
    let mut scratch = paths::scratch(memory)?;
    let (repository, repository_identity) = paths::open(repository, &mut scratch)?;
    let (artifacts, artifacts_identity) = paths::open(artifacts, &mut scratch)?;
    if artifacts_identity != root.identity() {
        return Err(LegacyIssue::Changed);
    }
    Ok(BoundDirectories {
        repository_identity,
        _repository: repository,
        _artifacts: artifacts,
        _scratch: scratch,
    })
}
