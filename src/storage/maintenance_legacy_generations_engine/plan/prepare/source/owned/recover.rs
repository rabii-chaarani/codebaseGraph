use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
    PreparedPrivateMetadata,
};
use crate::storage::maintenance_admission::PreparedControlUpdate;
use crate::storage::maintenance_legacy_generations_engine::{actions, is_native_payload};

pub(super) fn metadata(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    recovery: PreparedControlUpdate,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    if !metadata.payload().is_some_and(is_native_payload) {
        state.job = Some(job);
        return Ok(None);
    }
    actions::recovered_metadata(job, metadata, recovery, preparation.memory)
}
