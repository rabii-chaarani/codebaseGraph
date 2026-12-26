mod read;

use super::super::super::super::{
    projection::prepare_staging_projection,
    retire::{prepare_sealed_staging_work, SealedSlot},
};
use super::{ActiveSlot, Continuation, LegacyClosedVersion, MemoryBox, Preparation, StagingJob};

pub(super) fn resume(
    context: &Continuation<'_>,
    job: MemoryBox<StagingJob>,
    slot: ActiveSlot,
    original: LegacyClosedVersion,
) -> Preparation {
    if let Some(seal) = read::read(&slot, &original, context.memory)? {
        return prepare_sealed_staging_work(
            context,
            job,
            SealedSlot {
                slot,
                original,
                seal,
            },
        );
    }
    prepare_staging_projection(context, job, slot, original)
}
