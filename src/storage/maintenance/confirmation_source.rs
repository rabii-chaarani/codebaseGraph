use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance_admission::{
    prepare_legacy_confirmation_source, PreparedLegacyConfirmationSource,
};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};

pub(super) fn prepare_confirmation_source(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Option<MemoryBox<PreparedLegacyConfirmationSource>> {
    let source = prepare_legacy_confirmation_source(target, memory).ok()?;
    MemoryBox::new(source, memory).ok()
}
