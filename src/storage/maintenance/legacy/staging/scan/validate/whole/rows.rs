mod order;

use super::super::super::super::{extend_chain, STAGING_ROW_BYTES};
use super::{Scanner, StagingIssue, StagingRowWitness, TokenKind};

pub(super) fn complete(
    scan: &mut Scanner<'_>,
    template: StagingRowWitness,
    emit: &mut dyn FnMut(&StagingRowWitness) -> Result<(), StagingIssue>,
) -> Result<(u64, [u8; 32]), StagingIssue> {
    let mut count = 0u64;
    let mut chain = [0; 32];
    let mut previous = None;
    loop {
        let token = scan.token()?;
        if token.kind == TokenKind::ArrayEnd {
            return Ok((count, chain));
        }
        if token.kind != TokenKind::ObjectStart {
            return Err(StagingIssue::Unknown);
        }
        let mut row = template;
        row.ordinal = count;
        let row = scan.row(row)?;
        order::check(scan, previous, row.fields[0])?;
        previous = Some(row.fields[0]);
        let mut bytes = [0; STAGING_ROW_BYTES];
        row.encode(&mut bytes);
        extend_chain(&mut chain, &bytes);
        emit(&row)?;
        count = count.checked_add(1).ok_or(StagingIssue::Unknown)?;
    }
}
