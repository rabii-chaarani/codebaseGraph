use super::{FixedControlError, Job, LegacyClosedVersion};
use crate::storage::locks::RootedDirectory;
use std::fs::File;

pub(super) fn open(
    job: &Job,
    version: LegacyClosedVersion,
) -> Result<(File, File, RootedDirectory), FixedControlError> {
    let root =
        RootedDirectory::open_readonly_root(job.scope.artifact_root(), version.cache_identity())?;
    Ok((
        File::open(job.scope.database_path())?,
        File::open(job.scope.manifest_path())?,
        root,
    ))
}
