use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
    PreparedPrivateMetadata,
};
use crate::storage::maintenance_legacy_generations_engine::{
    plan::association, prepare_retiring_job,
};
use crate::storage::maintenance_legacy_guard::LegacyPhase;

pub(super) fn prepare(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    let version = job.owner.as_ref().unwrap().closed_version();
    if version.phase() == LegacyPhase::Preparing {
        drop(metadata);
        return association::prepare(preparation, state, job);
    }
    prepare_retiring_job(
        preparation.target,
        job,
        metadata,
        version,
        preparation.memory,
    )
}
