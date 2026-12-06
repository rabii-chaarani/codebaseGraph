use crate::storage::maintenance::inspection::validation::{
    span_reader::SpanReader, ByteSource, ValidationIssue,
};

mod bytes;

pub(super) fn matches<S: ByteSource + ?Sized>(
    raw: &mut SpanReader<'_, S>,
    byte: u8,
) -> Result<bool, ValidationIssue> {
    let mut encoded = [0; 6];
    for expected in bytes::encode(byte, &mut encoded) {
        if raw.next()? != Some(*expected) {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn end<S: ByteSource + ?Sized>(
    raw: &mut SpanReader<'_, S>,
) -> Result<bool, ValidationIssue> {
    Ok(raw.next()? == Some(b'"') && raw.next()?.is_none())
}
