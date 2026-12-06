use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
};
use crate::storage::maintenance_legacy_generations_engine::{work, Action, LegacyNativeScope};

mod managed;

pub(super) fn prepare(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    mut job: MemoryBox<Job>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    if job.mode == LegacyNativeScope::ManagedGeneration && !managed::ready(&mut job)? {
        state.job = Some(job);
        return Ok(None);
    }
    job.scope
        .refresh_enrollment_preparation(preparation.memory)?;
    work(job, Action::Enroll, preparation.memory)
}
