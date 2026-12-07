use super::Scanner;
use crate::storage::maintenance::collection::json::{JsonToken, TokenKind};
use crate::storage::maintenance::inspection::validation::Span;
use crate::storage::maintenance::legacy::association::LegacyIssue;

mod schema;
mod value;

pub(super) type Fields = [Option<Span>; 8];

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    root: JsonToken,
    edge: bool,
) -> Result<Fields, LegacyIssue> {
    if root.kind != TokenKind::ObjectStart {
        return Err(LegacyIssue::Unknown);
    }
    let mut fields = [None; 8];
    loop {
        let key = scanner.token()?;
        if key.kind == TokenKind::ObjectEnd {
            return Ok(fields);
        }
        value::record(scanner, key, &mut fields, edge)?;
    }
}

pub(super) fn required(fields: &Fields, index: usize) -> Result<Span, LegacyIssue> {
    fields[index].ok_or(LegacyIssue::Unknown)
}
