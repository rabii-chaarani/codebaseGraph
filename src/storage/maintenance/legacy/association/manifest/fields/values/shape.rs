use super::{JsonToken, LegacyIssue, Scanner};
use crate::storage::maintenance::collection::json::TokenKind;
use crate::storage::maintenance::legacy::association::Span;

pub(super) fn version(scanner: &Scanner<'_>, value: JsonToken) -> Result<(), LegacyIssue> {
    if scanner.uint(value)? != 5 {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}

pub(super) fn text(
    scanner: &Scanner<'_>,
    value: JsonToken,
    optional: bool,
) -> Result<(), LegacyIssue> {
    if !optional || value.kind != TokenKind::Null {
        scanner.string(value)?;
    }
    Ok(())
}

pub(super) fn files(scanner: &mut Scanner<'_>, value: JsonToken) -> Result<Span, LegacyIssue> {
    if value.kind != TokenKind::ObjectStart {
        return Err(LegacyIssue::Unknown);
    }
    scanner.skip(value)
}
