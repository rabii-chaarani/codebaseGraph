use super::{order, ManifestCursor};
use crate::storage::maintenance::collection::json::TokenKind;
use crate::storage::maintenance::legacy::association::{
    same_json, span, LegacyIssue, ManifestRecord, Scanner,
};

pub(super) fn advance(
    cursor: &mut ManifestCursor,
    scanner: &mut Scanner<'_>,
) -> Result<Option<ManifestRecord>, LegacyIssue> {
    let key = scanner.token()?;
    if key.kind == TokenKind::ObjectEnd {
        cursor.next_offset = key.start;
        cursor.done = true;
        return Ok(None);
    }
    if !matches!(key.kind, TokenKind::String { key: true, .. }) {
        return Err(LegacyIssue::Unknown);
    }
    let key_span = span(key);
    order::require(scanner, cursor.previous, key_span)?;
    let record = scanner.manifest_entry()?;
    if !same_json(scanner.source, key_span, record.path, scanner.memory)? {
        return Err(LegacyIssue::Unknown);
    }
    cursor.previous = Some(key_span);
    cursor.next_offset = scanner.token()?.start;
    Ok(Some(record))
}
