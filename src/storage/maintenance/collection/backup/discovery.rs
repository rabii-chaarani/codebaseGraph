use crate::storage::maintenance::collection::backup::{
    BackupAddress, BackupIssue, CleanupMemory, RootedDirectory,
};

use crate::storage::maintenance::MaintenanceCursor;
use std::io;

mod shards;

/// Fair discovery identifies a replacement address for subsequent proof.
pub(crate) fn select_missing_backup(
    root: &RootedDirectory,
    cursor: &MaintenanceCursor,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<BackupAddress>, BackupIssue> {
    let _floor = memory
        .reserve(16 * 1024)
        .map_err(|_| BackupIssue::ResourceLimit)?;
    let mut selection = cursor.selection();
    shards::visit(root, &mut selection, cancel).map_err(|error| {
        if error.kind() == io::ErrorKind::Interrupted {
            BackupIssue::Cancelled
        } else {
            BackupIssue::Io(error.kind())
        }
    })?;
    Ok(selection.selected().and_then(|(_, address)| {
        let len = address.0.iter().position(|byte| *byte == 0).unwrap_or(128);
        BackupAddress::parse(&address.0[..len])
    }))
}
