use super::{units, ByteSource, SpanReader, ValidationIssue};

pub(super) fn low<S: ByteSource + ?Sized>(
    raw: &mut SpanReader<'_, S>,
) -> Result<u32, ValidationIssue> {
    if raw.required()? != b'\\' || raw.required()? != b'u' {
        return Err(ValidationIssue::NonProducer);
    }
    let low = units::read(raw)?;
    if !(0xdc00..=0xdfff).contains(&low) {
        return Err(ValidationIssue::NonProducer);
    }
    Ok(low)
}
