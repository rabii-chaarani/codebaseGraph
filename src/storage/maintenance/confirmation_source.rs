use crate::storage::inventory::MaintenanceTarget;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::admission::prepare_legacy_confirmation_source,
    crate::storage::maintenance::lifecycle::admission::PreparedLegacyConfirmationSource,
};

pub(super) fn prepare_confirmation_source(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Option<MemoryBox<PreparedLegacyConfirmationSource>> {
    let source = prepare_legacy_confirmation_source(target, memory).ok()?;
    MemoryBox::new(source, memory).ok()
}
