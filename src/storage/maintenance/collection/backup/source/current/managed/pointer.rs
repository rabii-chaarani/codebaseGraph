use super::{BackupIssue, RootedDirectory};
use crate::storage::locks::{FixedControlKind, FixedFileStamp};
use crate::storage::managed::ActiveGeneration;

mod bytes;

pub(super) fn read(root: &RootedDirectory) -> Result<ActiveGeneration, BackupIssue> {
    let mut pointer = root.open_readonly_file(b"active.json")?;
    let before = FixedFileStamp::capture(&pointer, FixedControlKind::File)
        .map_err(|_| BackupIssue::Changed)?;
    if before.len() > 1024 {
        return Err(BackupIssue::Unknown);
    }
    let mut wire = [0; 1024];
    let len = bytes::read(&mut pointer, &mut wire)?;
    before.recheck(&pointer).map_err(|_| BackupIssue::Changed)?;
    before
        .recheck(&root.open_readonly_file(b"active.json")?)
        .map_err(|_| BackupIssue::Changed)?;
    serde_json::from_slice(&wire[..len]).map_err(|_| BackupIssue::Unknown)
}
