use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
    PreparedPrivateMetadata,
};
use {
    crate::storage::maintenance::legacy::generations_engine::is_native_payload,
    crate::storage::maintenance::legacy::generations_engine::prepare_control,
};

mod legacy;

pub(super) fn next(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    if metadata.payload().is_some_and(is_native_payload) {
        return prepare_control(
            preparation.target,
            preparation.domain,
            job,
            metadata,
            preparation.memory,
            preparation.cancel,
        );
    }
    legacy::prepare(preparation, state, job, metadata)
}
