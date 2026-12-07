use super::super::super::{invalid, staging::StagingProjectionBatch};
use super::super::errors::staging_error;
use super::StagingJob;
use super::{FixedControlError, Projection};

impl Projection<'_> {
    pub(super) fn batch<'job>(
        &self,
        job: &'job mut StagingJob,
    ) -> Result<&'job StagingProjectionBatch, FixedControlError> {
        if job.pending.is_none() {
            let StagingJob {
                projection, root, ..
            } = job;
            job.pending = projection
                .as_mut()
                .ok_or_else(invalid)?
                .advance(root, self.memory, self.cancel)
                .map_err(staging_error)?;
        }
        job.pending.as_deref().ok_or_else(invalid)
    }
}
