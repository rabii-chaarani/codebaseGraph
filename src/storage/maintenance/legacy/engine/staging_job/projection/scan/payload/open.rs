use super::super::super::super::super::staging;
use super::super::super::super::errors::staging_error;
use super::{FixedControlError, Projection, StagingJob};

impl Projection<'_> {
    pub(super) fn open_payload(
        &self,
        job: &mut StagingJob,
        name: &[u8],
    ) -> Result<(), FixedControlError> {
        job.projection = Some(
            staging::StagingProjection::new(
                &job.root,
                name,
                self.original.context_digest(),
                self.memory,
            )
            .map_err(staging_error)?,
        );
        Ok(())
    }
}
