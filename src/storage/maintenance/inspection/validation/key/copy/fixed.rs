use super::KeyBytes;
use crate::storage::maintenance::inspection::validation::ValidationIssue;

pub(super) fn copy(mut reader: impl KeyBytes, out: &mut [u8]) -> Result<usize, ValidationIssue> {
    let mut length = 0usize;
    while let Some(byte) = reader.next_key_byte()? {
        if length < out.len() {
            out[length] = byte;
        }
        length = length.checked_add(1).ok_or(ValidationIssue::Overflow)?;
    }
    if length > out.len() {
        Err(ValidationIssue::Schema)
    } else {
        Ok(length)
    }
}
