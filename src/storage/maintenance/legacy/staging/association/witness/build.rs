mod identifiers;

use super::super::super::{CleanupMemory, StagingIssue};
use super::super::repository::Repository;
use super::{ReplayStagingCertificates, ReplaySummary, RootedDirectory, StagingWitnesses};

impl<'a, R: ReplayStagingCertificates + ?Sized> StagingWitnesses<'a, R> {
    pub(in crate::storage::maintenance::legacy::staging::association) fn new(
        root: &'a RootedDirectory,
        replay: &'a R,
        context: [u8; 32],
        summary: ReplaySummary,
        cancel: &'a dyn Fn() -> bool,
        repository: &Repository<'a>,
        memory: &CleanupMemory,
    ) -> Result<Self, StagingIssue> {
        let ids = identifiers::source(repository, memory)?;
        Ok(Self {
            root,
            replay,
            context,
            summary,
            cancel,
            repository: repository.name,
            label: repository.label,
            repo_id: ids.repository,
            root_id: ids.root,
            contains_id: ids.contains,
        })
    }
}
