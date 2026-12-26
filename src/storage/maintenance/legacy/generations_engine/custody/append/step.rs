use super::PreparedAppend;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance::legacy::stream::{
    prepare_legacy_stream_step, PreparedLegacyStreamStep,
};
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

mod action;

pub(in super::super::super) fn prepare_step(
    target: &MaintenanceTarget,
    metadata: &PreparedPrivateMetadata,
    append: &PreparedAppend<'_>,
    pending: bool,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedLegacyStreamStep>, FixedControlError> {
    let action = action::build(append, pending, memory)?;
    prepare_legacy_stream_step(target, &metadata.origin_scope(), action, memory)
}
