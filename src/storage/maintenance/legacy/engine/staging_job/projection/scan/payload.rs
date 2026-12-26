mod open;

use super::super::choose::next_staging_payload;
use super::{stream, FixedControlError, Projection, StagingJob};

impl Projection<'_> {
    pub(super) fn select_payload(
        &self,
        job: &mut StagingJob,
        replay: &stream::LegacyStreamReplay<'_>,
    ) -> Result<(), FixedControlError> {
        let previous = job
            .projection
            .as_ref()
            .map(|projection| projection.checkpoint());
        if previous
            .as_ref()
            .is_some_and(|checkpoint| !checkpoint.finished())
        {
            return Ok(());
        }
        let (name, len) = next_staging_payload(
            &job.root,
            previous
                .as_ref()
                .map(|checkpoint| checkpoint.payload_name()),
        )?;
        if len == 0 {
            job.seal = Some(self.associate(job, replay)?);
        } else {
            self.open_payload(job, &name[..len])?;
        }
        Ok(())
    }
}
