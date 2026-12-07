use super::super::super::stream::LegacyStreamAction;
use super::super::super::{MemoryBox, Preparation};
use super::super::{continuation::Continuation, state::StagingJob, work::prepare::staging_work};
use super::{contents, membership, SealedSlot};

#[inline(never)]
pub(in crate::storage::maintenance::legacy::engine::staging_job) fn prepare_sealed_staging_work(
    context: &Continuation<'_>,
    mut job: MemoryBox<StagingJob>,
    sealed: SealedSlot,
) -> Preparation {
    let replay = membership::open(context, &sealed, &job.root)?;
    if !sealed.slot.header.done() {
        let scope = sealed.slot.bound.scope;
        drop(sealed.slot.bound.metadata);
        return StagingJob::publish(
            job,
            context.target,
            &scope,
            LegacyStreamAction::Done,
            context.memory,
        );
    }
    let action = contents::prepare(context, &mut job, &replay, &sealed)?;
    staging_work(job, action, context.memory)
}
