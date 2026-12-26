mod order;

use super::super::row;
use super::{Csv, Source, StagingIssue, StagingProjectionCheckpoint, StagingRowWitness};

pub(super) fn fill(
    csv: &mut Csv<'_>,
    source: &Source<'_>,
    checkpoint: &mut StagingProjectionCheckpoint,
    rows: &mut [Option<StagingRowWitness>],
    role: &[u8],
) -> Result<(), StagingIssue> {
    for slot in rows {
        let Some(line) = csv.next_line()? else { break };
        let fields = row::fields(&line, checkpoint.row.profile, role)?;
        order::check(source, checkpoint, &fields)?;
        let witness = row::record(
            checkpoint.row,
            checkpoint.rows,
            fields,
            &mut checkpoint.chain,
        );
        checkpoint.rows = checkpoint
            .rows
            .checked_add(1)
            .ok_or(StagingIssue::Unknown)?;
        checkpoint.previous = fields;
        *slot = Some(witness);
    }
    Ok(())
}

pub(super) fn close(
    checkpoint: &mut StagingProjectionCheckpoint,
    len: u64,
) -> Result<(), StagingIssue> {
    if checkpoint.next == len {
        if checkpoint.rows == 0 {
            return Err(StagingIssue::Unknown);
        }
        checkpoint.stage = 1;
    }
    Ok(())
}
