use super::*;
pub(super) fn hex_value(value: u8) -> Result<u8, RenderError> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        b'A'..=b'F' => Ok(value - b'A' + 10),
        _ => Err(RenderError::new(format!(
            "invalid percent-encoded nibble: {}",
            char::from(value)
        ))),
    }
}
