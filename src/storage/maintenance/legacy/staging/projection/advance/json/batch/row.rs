use super::super::super::super::super::{extend_chain, validation, STAGING_ROW_BYTES};
use super::{Scanner, StagingIssue, StagingProjectionCheckpoint, StagingRowWitness};
use std::cmp::Ordering;

pub(super) fn record(
    scan: &mut Scanner<'_>,
    checkpoint: &mut StagingProjectionCheckpoint,
) -> Result<StagingRowWitness, StagingIssue> {
    let mut row = checkpoint.row;
    row.ordinal = checkpoint.rows;
    let row = scan.row(row)?;
    if checkpoint.rows > 0
        && validation::compare_decoded_spans(
            scan.source,
            checkpoint.previous[0],
            scan.source,
            row.fields[0],
            scan.memory,
        )? != Ordering::Less
    {
        return Err(StagingIssue::Unknown);
    }
    let mut bytes = [0; STAGING_ROW_BYTES];
    row.encode(&mut bytes);
    extend_chain(&mut checkpoint.chain, &bytes);
    checkpoint.rows = checkpoint
        .rows
        .checked_add(1)
        .ok_or(StagingIssue::Unknown)?;
    checkpoint.previous[0] = row.fields[0];
    Ok(row)
}
