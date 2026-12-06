use super::ValidationIssue;

pub(super) fn byte(escape: u8) -> Result<u8, ValidationIssue> {
    match escape {
        b'"' | b'\\' | b'/' => Ok(escape),
        b'b' => Ok(8),
        b'f' => Ok(12),
        b'n' => Ok(10),
        b'r' => Ok(13),
        b't' => Ok(9),
        _ => Err(ValidationIssue::NonProducer),
    }
}
