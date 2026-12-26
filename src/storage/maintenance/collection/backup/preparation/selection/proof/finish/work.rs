use crate::storage::maintenance::collection::backup::{
    BackupAction, BackupWork, CleanupMemory, FixedControlError, MemoryBox,
};

use crate::storage::maintenance::legacy::stream::step::PreparedLegacyStreamStep;

#[inline(never)]
pub(super) fn pending_work(
    memory: &CleanupMemory,
) -> Result<MemoryBox<BackupWork>, FixedControlError> {
    MemoryBox::new(
        BackupWork {
            unknown: false,
            action: BackupAction::PreparationPending,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
#[inline(never)]
pub(super) fn association_work(
    step: MemoryBox<PreparedLegacyStreamStep>,
    memory: &CleanupMemory,
) -> Result<MemoryBox<BackupWork>, FixedControlError> {
    MemoryBox::new(
        BackupWork {
            unknown: false,
            action: BackupAction::Association {
                step,
                committed: MemoryBox::new(None, memory).map_err(FixedControlError::Resource)?,
            },
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
