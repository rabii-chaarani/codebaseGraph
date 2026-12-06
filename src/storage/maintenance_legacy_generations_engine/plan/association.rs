use super::Preparation;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_generations_engine::{
    invalid, Job, LegacyNativePreparationState, LegacyNativeWork,
};

mod observe;
mod progress;
mod retire;

#[inline(never)]
pub(super) fn prepare(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: MemoryBox<Job>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    let version = job.owner.as_ref().ok_or_else(invalid)?.closed_version();
    if job.proof.is_some() {
        return retire::prepare(job, preparation.memory);
    }
    let progress = observe::advance(preparation, state, &job, version)?;
    progress::apply(preparation, state, job, progress)
}
