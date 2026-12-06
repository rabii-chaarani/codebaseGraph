use super::Preparation;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_generations_engine::{
    work, Action, Job, LegacyNativePreparationState, LegacyNativeWork,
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
