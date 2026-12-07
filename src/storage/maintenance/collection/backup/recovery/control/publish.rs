use crate::storage::maintenance::collection::backup::{
    BackupAction, BackupWork, CleanupMemory, FixedControlError, MemoryBox, PreparedPrivateMetadata,
};

use super::reset;

mod prepare;

pub(in crate::storage::maintenance::collection::backup) fn control_work(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    control: &[u8],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<BackupWork>, FixedControlError> {
    let reset_stream = reset::from_old_control(&metadata, control, memory, cancel)?;
    let update = prepare::boxed_backup_control(&metadata, control, memory)?;
    MemoryBox::new(
        BackupWork {
            unknown: false,
            action: BackupAction::Control {
                metadata,
                update,
                reset_stream,
            },
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
