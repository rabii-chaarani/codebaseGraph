use crate::storage::{
    inventory::MaintenanceTarget,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::admission::{
            prepare_legacy_confirmation_source, PreparedLegacyConfirmationSource,
        },
    },
};

pub(super) fn prepare_confirmation_source(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Option<MemoryBox<PreparedLegacyConfirmationSource>> {
    let source = prepare_legacy_confirmation_source(target, memory).ok()?;
    MemoryBox::new(source, memory).ok()
}
