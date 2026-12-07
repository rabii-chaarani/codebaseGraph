use crate::storage::maintenance::collection::backup::{
    BackupAction, BackupWork, CleanupMemory, FixedControlError, MemoryBox,
};

pub(super) type Outcome = Result<Option<MemoryBox<BackupWork>>, FixedControlError>;

pub(in crate::storage::maintenance::collection::backup::preparation) fn boxed_effect(
    action: BackupAction,
    memory: &CleanupMemory,
) -> Outcome {
    MemoryBox::new(
        BackupWork {
            unknown: false,
            action,
        },
        memory,
    )
    .map(Some)
    .map_err(FixedControlError::Resource)
}
