use super::super::super::{stream, CleanupMemory, FixedControlError, MaintenanceTarget, MemoryBox};

#[inline(never)]
pub(in crate::storage::maintenance::legacy::engine::staging_job) fn staging_step(
    target: &MaintenanceTarget,
    scope: &crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    action: stream::LegacyStreamAction,
    memory: &CleanupMemory,
) -> Result<MemoryBox<stream::PreparedLegacyStreamStep>, FixedControlError> {
    stream::prepare_legacy_stream_step(target, scope, action, memory)
}
