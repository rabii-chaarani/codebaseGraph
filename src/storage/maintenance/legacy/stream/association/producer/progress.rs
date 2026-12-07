mod complete;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::association::producer::association_error;
use crate::storage::maintenance::legacy::stream::association::state::AssociationTransportState;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::association::LegacyAssociationPreparation,
    crate::storage::maintenance::legacy::association::LegacyProgress,
};

pub(super) fn retain(
    result: LegacyProgress,
    job: &mut Option<MemoryBox<LegacyAssociationPreparation>>,
    transport: &mut AssociationTransportState,
    memory: &CleanupMemory,
) -> Result<bool, FixedControlError> {
    match result {
        LegacyProgress::Pending => Ok(false),
        LegacyProgress::CacheValidated(certificate) => {
            transport.pending = Some(certificate);
            transport.checkpoint = Some(
                job.as_ref()
                    .unwrap()
                    .checkpoint_after_cache()
                    .map_err(association_error)?,
            );
            Ok(true)
        }
        LegacyProgress::Complete(association) => {
            let (database, manifest) = job.take().unwrap().into_inner().into_source_handles();
            transport.completed = Some(complete::box_result(
                association,
                database,
                manifest,
                memory,
            )?);
            Ok(true)
        }
    }
}
