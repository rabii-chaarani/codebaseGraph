mod batch;

use super::super::{
    CleanupMemory, Source, StagingIssue, StagingProjectionCheckpoint, StagingRowWitness,
    STAGING_ROWS_PER_BATCH,
};
use super::{input::Csv, schema};

pub(in crate::storage::maintenance::legacy::staging) fn project_csv(
    source: &Source<'_>,
    checkpoint: &mut StagingProjectionCheckpoint,
    rows: &mut [Option<StagingRowWitness>; STAGING_ROWS_PER_BATCH],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<(), StagingIssue> {
    let _floor = memory.reserve(std::mem::size_of::<Csv<'_>>() + 8192)?;
    let role = schema::role(checkpoint.row.profile)?;
    let mut csv = Csv::new(source, checkpoint.next, cancel);
    if checkpoint.next == 0 {
        csv.header()?;
    }
    batch::fill(&mut csv, source, checkpoint, rows, role)?;
    checkpoint.next = csv.offset;
    batch::close(checkpoint, source.len)
}
