use super::super::decoder::json::Decoded;
use crate::storage::maintenance::inspection::validation::span_reader::SpanReader;
use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};

use super::spelling;

pub(in crate::storage::maintenance::inspection::validation) fn producer_string<
    S: ByteSource + ?Sized,
>(
    source: &S,
    span: Span,
) -> Result<bool, ValidationIssue> {
    let mut decoded = Decoded::new(source, span)?;
    let mut raw = SpanReader::new(source, span)?;
    if raw.required()? != b'"' {
        return Ok(false);
    }
    while let Some(b) = decoded.next()? {
        if !spelling::matches(&mut raw, b)? {
            return Ok(false);
        }
    }
    spelling::end(&mut raw)
}
