use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::admission::prepare_private_metadata_boxed,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

#[inline(never)]
pub(in crate::storage::maintenance::legacy::stream) fn box_source(
    target: &MaintenanceTarget,
    scope: &RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedPrivateMetadata>, FixedControlError> {
    prepare_private_metadata_boxed(target, scope, memory)
}

use {
    crate::storage::maintenance::legacy::stream::step::action::LegacyStreamAction,
    crate::storage::maintenance::legacy::stream::step::owned::PreparedLegacyStreamStep,
    crate::storage::maintenance::legacy::stream::step::prepare::prepare_stream_step_from_metadata,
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
