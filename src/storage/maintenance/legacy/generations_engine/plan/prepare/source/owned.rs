use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
    PreparedPrivateMetadata,
};
use crate::storage::maintenance::lifecycle::admission::prepare_metadata_recovery;

mod recover;
mod transition;

pub(super) fn prepare(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    mut job: MemoryBox<Job>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    job.refresh_current()?;
    if let Some(recovery) = prepare_metadata_recovery(&metadata, preparation.memory)? {
        return recover::metadata(preparation, state, job, metadata, recovery);
    }
    transition::next(preparation, state, job, metadata)
}
