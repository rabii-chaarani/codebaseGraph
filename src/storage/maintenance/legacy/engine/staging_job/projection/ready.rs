use super::super::super::{MemoryBox, Preparation};
use super::super::{
    continuation::Continuation, metadata::slot::ActiveSlot, operation::StagingAction,
    state::StagingJob, work::prepare::staging_work,
};
use super::{stream, LegacyClosedVersion, Projection};

#[inline(never)]
pub(in crate::storage::maintenance::legacy::engine::staging_job) fn prepare_staging_projection(
    context: &Continuation<'_>,
    mut job: MemoryBox<StagingJob>,
    slot: ActiveSlot,
    original: LegacyClosedVersion,
) -> Preparation {
    let projection = Projection {
        target: context.target,
        metadata: &slot.bound.metadata,
        header: &slot.header,
        original,
        memory: context.memory,
        cancel: context.cancel,
    };
    let action = projection.prepare(&mut job)?;
    // Retain the exact slot that authenticated these bytes until guarded stream preparation.
    let step = stream::prepare_stream_step_from_metadata(
        slot.bound.metadata,
        &slot.bound.scope,
        action,
        context.memory,
    )?;
    staging_work(job, StagingAction::Stream(step), context.memory)
}
