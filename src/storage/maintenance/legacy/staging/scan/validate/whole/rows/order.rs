use super::super::super::super::super::{validation, Span};
use super::{Scanner, StagingIssue};
use std::cmp::Ordering;

pub(super) fn check(
    scan: &Scanner<'_>,
    previous: Option<Span>,
    current: Span,
) -> Result<(), StagingIssue> {
    if let Some(prior) = previous {
        if validation::compare_decoded_spans(scan.source, prior, scan.source, current, scan.memory)?
            != Ordering::Less
        {
            return Err(StagingIssue::Unknown);
        }
    }
    Ok(())
}
