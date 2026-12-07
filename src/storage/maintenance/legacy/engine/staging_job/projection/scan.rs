mod associate;
mod payload;

use super::StagingJob;
use super::{stream, FixedControlError, Projection};

impl Projection<'_> {
    #[inline(never)]
    pub(super) fn prepare(
        &self,
        job: &mut StagingJob,
    ) -> Result<stream::LegacyStreamAction, FixedControlError> {
        let replay = stream::LegacyStreamReplay::new(
            self.metadata,
            &self.original,
            self.original.context_digest(),
            self.memory,
        )?;
        self.restore(job, &replay)?;
        self.select_payload(job, &replay)?;
        if let Some(association) = job.seal {
            return self.seal_frame(&association);
        }
        let batch = self.batch(job)?;
        self.batch_frame(batch)
    }
}
