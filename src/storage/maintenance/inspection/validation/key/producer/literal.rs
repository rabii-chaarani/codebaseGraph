use super::super::decoder::json::Decoded;
use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};

pub(in crate::storage::maintenance::inspection::validation) fn equals<S: ByteSource + ?Sized>(
    source: &S,
    span: Span,
    expected: &[u8],
) -> Result<bool, ValidationIssue> {
    let mut decoded = Decoded::new(source, span)?;
    for b in expected {
        if decoded.next()? != Some(*b) {
            return Ok(false);
        }
    }
    Ok(decoded.next()?.is_none())
}
