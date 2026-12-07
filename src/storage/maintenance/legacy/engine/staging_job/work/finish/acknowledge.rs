use super::super::super::super::{invalid, stream, FixedControlError};
use super::super::super::errors::staging_error;
use super::StagingWork;

impl StagingWork {
    pub(super) fn acknowledge_checkpoint(&mut self) -> Result<(), FixedControlError> {
        if let Some(stream::CommittedLegacyStreamStep::Checkpoint { ack, .. }) = self.result.take()
        {
            let job = self.job.as_mut().ok_or_else(invalid)?;
            if let Some(batch) = job.pending.as_ref() {
                if batch.checkpoint.digest() != ack {
                    return Err(invalid());
                }
                job.projection
                    .as_mut()
                    .ok_or_else(invalid)?
                    .acknowledge(ack)
                    .map_err(staging_error)?;
                job.pending = None;
            }
        }
        Ok(())
    }
}
