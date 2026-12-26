mod contents;

use super::super::super::validation;
use super::{
    resources, Association, ReplayStagingCertificates, Repository, StagingAssociation,
    StagingIssue, StagingWitnesses,
};

impl<R: ReplayStagingCertificates + ?Sized> Association<'_, R> {
    pub(super) fn check(&self) -> Result<StagingAssociation, StagingIssue> {
        if (self.cancel)() {
            return Err(StagingIssue::Cancelled);
        }
        let _floor = resources::reserve::<R>(self.memory)?;
        (self.source_check)()?;
        let repository = Repository::open(self.repository_root)?;
        let summary = self.inventory()?;
        let witnesses = StagingWitnesses::new(
            self.root,
            self.replay,
            self.context,
            summary,
            self.cancel,
            &repository,
            self.memory,
        )?;
        validation::join_selected_witnesses(&witnesses, self.memory, self.capacity)?;
        self.recheck(summary.payloads, repository.id)?;
        Ok(StagingAssociation {
            root: self.root.identity(),
            repository: repository.id,
            source_context: self.context,
            summary,
        })
    }
}
