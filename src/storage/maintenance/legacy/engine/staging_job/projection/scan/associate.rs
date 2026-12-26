use super::super::super::super::staging::{
    associate_staging_bundle, StagingAssociation, StagingIssue,
};
use super::super::super::errors::staging_error;
use super::{stream, FixedControlError, Projection, StagingJob};

impl Projection<'_> {
    pub(super) fn associate(
        &self,
        job: &StagingJob,
        replay: &stream::LegacyStreamReplay<'_>,
    ) -> Result<StagingAssociation, FixedControlError> {
        associate_staging_bundle(
            &job.root,
            &self.target.repository_root,
            self.original.context_digest(),
            replay,
            256,
            self.memory,
            self.cancel,
            &|| self.current(job),
        )
        .map_err(staging_error)
    }

    fn current(&self, job: &StagingJob) -> Result<(), StagingIssue> {
        let owner = job.owner.as_ref().ok_or(StagingIssue::Changed)?;
        if owner
            .is_current(self.memory)
            .map_err(|_| StagingIssue::Changed)?
        {
            Ok(())
        } else {
            Err(StagingIssue::Changed)
        }
    }
}
