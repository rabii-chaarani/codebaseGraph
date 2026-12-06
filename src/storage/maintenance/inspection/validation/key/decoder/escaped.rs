use crate::storage::maintenance::inspection::validation::span_reader::SpanReader;
use crate::storage::maintenance::inspection::validation::{ByteSource, ValidationIssue};
mod scalar;
mod simple;

pub(super) fn read<S: ByteSource + ?Sized>(
    raw: &mut SpanReader<'_, S>,
    pending: &mut [u8; 4],
    at: &mut usize,
    filled: &mut usize,
) -> Result<u8, ValidationIssue> {
    let escape = raw.required()?;
    if escape != b'u' {
        return simple::byte(escape);
    }
    let character = scalar::read(raw)?;
    *filled = character.encode_utf8(pending).len();
    *at = 1;
    Ok(pending[0])
}
