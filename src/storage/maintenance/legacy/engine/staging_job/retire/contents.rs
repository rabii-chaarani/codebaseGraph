mod leaf;
mod transition;

use super::super::super::{invalid, stream, FixedControlError};
use super::super::state::StagingJob;
use super::super::{continuation::Continuation, operation::StagingAction};
use super::SealedSlot;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

pub(super) fn prepare(
    context: &Continuation<'_>,
    job: &mut StagingJob,
    replay: &stream::LegacyStreamReplay<'_>,
    sealed: &SealedSlot,
) -> Result<StagingAction, FixedControlError> {
    match job.phase()? {
        LegacyPhase::Preparing => transition::retire(job, sealed.seal, context.memory),
        LegacyPhase::Retiring => leaf::prepare_next(context, job, replay, sealed),
        _ => Err(invalid()),
    }
}
