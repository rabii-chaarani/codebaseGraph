use crate::storage::maintenance::inspection::validation::span_reader::SpanReader;
use crate::storage::maintenance::inspection::validation::{ByteSource, ValidationIssue};

pub(super) fn read<S: ByteSource + ?Sized>(
    raw: &mut SpanReader<'_, S>,
    first: u8,
    bytes: &mut [u8; 4],
) -> Result<usize, ValidationIssue> {
    let length = match first {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return Err(ValidationIssue::NonProducer),
    };
    bytes[0] = first;
    for byte in &mut bytes[1..length] {
        *byte = raw.required()?;
    }
    std::str::from_utf8(&bytes[..length]).map_err(|_| ValidationIssue::NonProducer)?;
    Ok(length)
}
