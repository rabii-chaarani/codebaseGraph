use super::{ByteSource, SpanReader, ValidationIssue};

pub(super) fn read<S: ByteSource + ?Sized>(
    raw: &mut SpanReader<'_, S>,
) -> Result<u32, ValidationIssue> {
    let mut value = 0;
    for _ in 0..4 {
        let b = raw.required()?;
        let v = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => return Err(ValidationIssue::NonProducer),
        };
        value = value * 16 + u32::from(v);
    }
    Ok(value)
}
