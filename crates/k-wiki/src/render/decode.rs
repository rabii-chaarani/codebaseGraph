use super::*;
pub(super) fn decode_segment(segment: &str) -> Result<String, RenderError> {
    let bytes = segment.as_bytes();
    let mut decoded = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                if index + 2 >= bytes.len() {
                    return Err(RenderError::new(format!(
                        "invalid percent-encoding in route segment: {segment}"
                    )));
                }
                let value = hex_value(bytes[index + 1])? << 4 | hex_value(bytes[index + 2])?;
                decoded.push(value);
                index += 3;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }

    let decoded = String::from_utf8(decoded)
        .map_err(|_| RenderError::new(format!("route segment is not valid utf-8: {segment}")))?;
    validate_logical_segment(&decoded)?;
    Ok(decoded)
}
