use super::Preparation;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use {
    crate::storage::maintenance::legacy::generations_engine::work,
    crate::storage::maintenance::legacy::generations_engine::Action,
    crate::storage::maintenance::legacy::generations_engine::Job,
    crate::storage::maintenance::legacy::generations_engine::LegacyNativePreparationState,
    crate::storage::maintenance::legacy::generations_engine::LegacyNativeWork,
};

mod source;

#[inline(never)]
pub(in super::super) fn job(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    mut job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    let recovering = {
        let job = &mut *job;
        job.scope
            .refresh_publication_recovery(preparation.memory, job.owner.as_ref())?
    };
    if recovering {
        return work(job, Action::Recover, preparation.memory);
    }
    source::prepare(preparation, state, job, metadata)
}
