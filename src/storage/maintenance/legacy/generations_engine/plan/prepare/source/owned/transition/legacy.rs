use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
    PreparedPrivateMetadata,
};
use crate::storage::maintenance::legacy::guard::LegacyPhase;
use {
    crate::storage::maintenance::legacy::generations_engine::custody,
    crate::storage::maintenance::legacy::generations_engine::plan::association,
};

pub(super) fn prepare(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    let version = job.closed_version();
    if version.phase() == LegacyPhase::Preparing {
        drop(metadata);
        return association::prepare(preparation, state, job);
    }
    custody::prepare(preparation, job, metadata)
}
