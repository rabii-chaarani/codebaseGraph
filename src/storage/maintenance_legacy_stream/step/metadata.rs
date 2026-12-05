use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_admission::{
    prepare_private_metadata_boxed, PreparedPrivateMetadata, RootOriginBinding,
};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};

#[inline(never)]
pub(in crate::storage::maintenance_legacy_stream) fn box_source(
    target: &MaintenanceTarget,
    scope: &RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedPrivateMetadata>, FixedControlError> {
    prepare_private_metadata_boxed(target, scope, memory)
}

use crate::storage::maintenance_legacy_stream::step::{
    action::LegacyStreamAction, owned::PreparedLegacyStreamStep,
    prepare::prepare_stream_step_from_metadata,
};

#[inline(never)]
pub(crate) fn prepare_legacy_stream_step(
    target: &MaintenanceTarget,
    scope: &RootOriginBinding,
    action: LegacyStreamAction,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyStreamStep>, FixedControlError> {
    let metadata = box_source(target, scope, memory)?;
    prepare_stream_step_from_metadata(metadata, scope, action, memory)
}
