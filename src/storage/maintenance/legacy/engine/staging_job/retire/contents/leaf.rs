mod prepare;
mod select;

use super::{stream, Continuation, FixedControlError, SealedSlot, StagingAction, StagingJob};

pub(super) fn prepare_next(
    context: &Continuation<'_>,
    job: &mut StagingJob,
    replay: &stream::LegacyStreamReplay<'_>,
    sealed: &SealedSlot,
) -> Result<StagingAction, FixedControlError> {
    if let Some(certificate) = select::first_remaining(replay, &job.root, context.cancel)? {
        return prepare::verified(job, sealed, certificate, context);
    }
    super::transition::complete(job, sealed.original, context.memory)
}
