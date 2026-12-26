use crate::storage::{
    inventory::MaintenanceTarget,
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::admission::{
            prepare_private_metadata, PreparedPrivateMetadata, RootOriginBinding,
        },
    },
};

use super::super::super::memory::boxed;

#[inline(never)]
pub(super) fn prepare_generation_metadata(
    target: &MaintenanceTarget,
    scope: &RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedPrivateMetadata>>, FixedControlError> {
    let metadata = match prepare_private_metadata(target, scope, memory) {
        Ok(metadata) => metadata,
        Err(FixedControlError::Resource(error)) => return Err(FixedControlError::Resource(error)),
        Err(_) => return Ok(None),
    };
    boxed(metadata, memory).map(Some)
}
