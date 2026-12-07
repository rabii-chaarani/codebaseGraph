use super::super::super::super::scan::Scanner;
use super::{StagingIssue, StagingProjectionCheckpoint};
use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};

pub(super) fn advance(
    scan: &mut Scanner<'_>,
    checkpoint: &mut StagingProjectionCheckpoint,
    next: JsonToken,
) -> Result<(), StagingIssue> {
    match next.kind {
        TokenKind::ArrayEnd => {
            if checkpoint.rows == 0 || scan.reader.next_token()?.is_some() {
                return Err(StagingIssue::Unknown);
            }
            checkpoint.next = scan.source.len;
            checkpoint.stage = 1;
        }
        TokenKind::ObjectStart => checkpoint.next = next.start,
        _ => return Err(StagingIssue::Unknown),
    }
    Ok(())
}
