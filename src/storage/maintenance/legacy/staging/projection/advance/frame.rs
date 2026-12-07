mod batch;
mod fill;

use super::super::super::{recheck, Source};
use super::super::StagingProjectionCheckpoint;
use super::{CleanupMemory, MemoryBox, RootedDirectory, StagingIssue, StagingProjectionBatch};

pub(super) fn project(
    root: &RootedDirectory,
    mut checkpoint: StagingProjectionCheckpoint,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<StagingProjectionBatch>, StagingIssue> {
    if root.identity() != checkpoint.row.parent {
        return Err(StagingIssue::Changed);
    }
    let row = &checkpoint.row;
    let file = root.open_readonly_file(&row.name[..usize::from(row.name_len)])?;
    recheck(row.stamp, &file)?;
    let source = Source {
        file: &file,
        len: row.stamp.len(),
    };
    let mut batch = batch::allocate(checkpoint, memory)?;
    fill::populate(&mut batch, &mut checkpoint, &source, memory, cancel)?;
    recheck(checkpoint.row.stamp, &file)?;
    if cancel() {
        return Err(StagingIssue::Cancelled);
    }
    batch.checkpoint = checkpoint;
    Ok(batch)
}
