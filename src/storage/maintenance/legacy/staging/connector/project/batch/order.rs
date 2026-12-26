use super::super::super::super::{compare_ascii, Span};
use super::{Source, StagingIssue, StagingProjectionCheckpoint};
use std::cmp::Ordering;

pub(super) fn check(
    source: &Source<'_>,
    checkpoint: &StagingProjectionCheckpoint,
    fields: &[Span; 3],
) -> Result<(), StagingIssue> {
    if checkpoint.rows > 0 {
        let left = compare_ascii(source, checkpoint.previous[0], source, fields[0])?;
        let right = compare_ascii(source, checkpoint.previous[1], source, fields[1])?;
        if left.then(right) != Ordering::Less {
            return Err(StagingIssue::Unknown);
        }
    }
    Ok(())
}
