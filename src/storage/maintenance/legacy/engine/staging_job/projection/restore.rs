use super::super::super::{invalid, staging};
use super::super::errors::staging_error;
use super::StagingJob;
use super::{stream, FixedControlError, Projection};

impl Projection<'_> {
    pub(super) fn restore(
        &self,
        job: &mut StagingJob,
        replay: &stream::LegacyStreamReplay<'_>,
    ) -> Result<(), FixedControlError> {
        if job.projection.is_some() {
            return Ok(());
        }
        if let Ok(bytes) = replay.checkpoint() {
            let checkpoint = staging::StagingProjectionCheckpoint::decode(
                bytes.as_slice().try_into().map_err(|_| invalid())?,
            )
            .map_err(staging_error)?;
            job.projection = Some(
                staging::StagingProjection::restore(
                    &job.root,
                    checkpoint,
                    self.original.context_digest(),
                    self.memory,
                )
                .map_err(staging_error)?,
            );
        }
        Ok(())
    }
}
