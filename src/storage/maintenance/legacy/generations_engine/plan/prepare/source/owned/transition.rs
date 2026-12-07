use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
    PreparedPrivateMetadata,
};
use {
    crate::storage::maintenance::legacy::generations_engine::control,
    crate::storage::maintenance::legacy::generations_engine::is_native_payload,
};

mod legacy;

pub(super) fn next(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    if metadata.payload().is_some_and(is_native_payload) {
        return control::prepare::work(preparation, job, metadata);
    }
    legacy::prepare(preparation, state, job, metadata)
}
