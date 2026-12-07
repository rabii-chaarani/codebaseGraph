mod row;

use super::super::super::super::scan::Scanner;
use super::{StagingIssue, StagingProjectionCheckpoint, StagingRowWitness};
use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};

pub(super) fn fill(
    scan: &mut Scanner<'_>,
    checkpoint: &mut StagingProjectionCheckpoint,
    slots: &mut [Option<StagingRowWitness>],
) -> Result<JsonToken, StagingIssue> {
    let mut next = scan.token()?;
    for slot in slots {
        if next.kind == TokenKind::ArrayEnd {
            break;
        }
        if next.kind != TokenKind::ObjectStart {
            return Err(StagingIssue::Unknown);
        }
        *slot = Some(row::record(scan, checkpoint)?);
        next = scan.token()?;
    }
    Ok(next)
}
