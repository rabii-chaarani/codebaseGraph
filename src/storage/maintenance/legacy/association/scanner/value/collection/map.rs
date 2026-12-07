use super::{JsonToken, LegacyIssue, Scanner, TokenKind};
use crate::storage::maintenance::inspection::validation::{compare_decoded_spans, Span};
use crate::storage::maintenance::legacy::association::span;
use std::cmp::Ordering;

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    key: JsonToken,
    previous: &mut Option<Span>,
) -> Result<(), LegacyIssue> {
    if !matches!(key.kind, TokenKind::String { key: true, .. }) {
        return Err(LegacyIssue::Unknown);
    }
    let next = span(key);
    if let Some(old) = previous {
        if compare_decoded_spans(scanner.source, *old, scanner.source, next, scanner.memory)?
            != Ordering::Less
        {
            return Err(LegacyIssue::Unknown);
        }
    }
    *previous = Some(next);
    let value = scanner.token()?;
    scanner.string(value)?;
    Ok(())
}
