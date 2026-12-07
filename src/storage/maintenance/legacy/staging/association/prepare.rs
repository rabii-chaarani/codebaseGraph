mod check;
mod resources;

use super::super::{
    CleanupMemory, ReplayStagingCertificates, RootedDirectory, StagingAssociation, StagingIssue,
};
use super::{repository::Repository, witness::StagingWitnesses};
use std::path::Path;

struct Association<'a, R: ReplayStagingCertificates + ?Sized> {
    root: &'a RootedDirectory,
    repository_root: &'a Path,
    context: [u8; 32],
    replay: &'a R,
    capacity: usize,
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
    source_check: &'a dyn Fn() -> Result<(), StagingIssue>,
}

/// Associate the complete staged bundle by bounded exact row, endpoint, and source joins.
#[allow(clippy::too_many_arguments)]
pub(crate) fn associate_staging_bundle<R: ReplayStagingCertificates + ?Sized>(
    root: &RootedDirectory,
    repository_root: &Path,
    context: [u8; 32],
    replay: &R,
    capacity: usize,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    source_check: &dyn Fn() -> Result<(), StagingIssue>,
) -> Result<StagingAssociation, StagingIssue> {
    Association {
        root,
        repository_root,
        context,
        replay,
        capacity,
        memory,
        cancel,
        source_check,
    }
    .check()
}
