use super::{Job, LegacyNativePreparationState, MemoryBox, Preparation, PreparedPrivateMetadata};
use {
    crate::storage::maintenance::legacy::generations_engine::control,
    crate::storage::maintenance::legacy::generations_engine::is_native_payload,
};

use crate::storage::maintenance::legacy::guard::LegacyPhase;
use {
    crate::storage::maintenance::legacy::generations_engine::custody,
    crate::storage::maintenance::legacy::generations_engine::plan::association,
};

pub(super) fn next(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> crate::storage::maintenance::legacy::generations_engine::work::WorkResult {
    if metadata.payload().is_some_and(is_native_payload) {
        return control::prepare::work(preparation, job, metadata);
    }
    let version = job.closed_version();
    if version.phase() == LegacyPhase::Preparing {
        drop(metadata);
        return association::prepare(preparation, state, job);
    }
    custody::prepare(preparation, job, metadata)
}
