mod batch;
mod cursor;
mod reader;

use super::super::super::{CleanupMemory, Source, StagingIssue};
use super::super::{StagingProjectionCheckpoint, StagingRowWitness};

pub(super) fn project(
    source: &Source<'_>,
    checkpoint: &mut StagingProjectionCheckpoint,
    slots: &mut [Option<StagingRowWitness>],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<(), StagingIssue> {
    let mut scan = reader::resume(source, checkpoint.next, memory, cancel)?;
    let next = batch::fill(&mut scan, checkpoint, slots)?;
    cursor::advance(&mut scan, checkpoint, next)
}
