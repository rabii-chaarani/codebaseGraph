mod complete;

use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        legacy::{
            association::{LegacyAssociationPreparation, LegacyProgress},
            stream::association::{producer::association_error, state::AssociationTransportState},
        },
    },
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
