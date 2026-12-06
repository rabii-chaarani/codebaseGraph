use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
    PreparedPrivateMetadata,
};
use crate::storage::maintenance::legacy::guard::LegacyPhase;
use {
    crate::storage::maintenance::legacy::generations_engine::plan::association,
    crate::storage::maintenance::legacy::generations_engine::prepare_retiring_job,
};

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
