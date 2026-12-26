use super::Span;
use crate::storage::maintenance::inspection::validation::compare_decoded_spans;
use crate::storage::maintenance::legacy::association::{LegacyIssue, Scanner};
use std::cmp::Ordering;

pub(super) fn require(
    scanner: &Scanner<'_>,
    previous: Option<Span>,
    key: Span,
) -> Result<(), LegacyIssue> {
    if let Some(previous) = previous {
        let source = scanner.source;
        if compare_decoded_spans(source, previous, source, key, scanner.memory)? != Ordering::Less {
            return Err(LegacyIssue::Unknown);
        }
    }
    Ok(())
}
