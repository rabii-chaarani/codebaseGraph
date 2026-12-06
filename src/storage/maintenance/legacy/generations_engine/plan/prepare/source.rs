use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
    PreparedPrivateMetadata,
};

mod enroll;
mod owned;

pub(super) fn prepare(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    if job.owner.is_none() {
        return enroll::prepare(preparation, state, job);
    }
    owned::prepare(preparation, state, job, metadata)
}
