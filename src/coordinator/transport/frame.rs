use super::*;
pub(super) fn buffer() -> Result<Vec<u8>, String> {
    let mut payload = Vec::new();
    payload
        .try_reserve(4096)
        .map_err(|_| "repository coordinator frame allocation failed".to_string())?;
    Ok(payload)
}
pub(super) fn encode(value: &impl Serialize) -> Result<Vec<u8>, String> {
    let mut payload = buffer()?;
    serde_json::to_writer(&mut payload, value)
        .map_err(|error| format!("failed to encode repository coordinator frame: {error}"))?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err(format!(
            "repository coordinator frame exceeds {MAX_FRAME_BYTES} bytes"
        ));
    }
    payload.push(b'\n');
    Ok(payload)
}
pub(super) fn append(payload: &mut Vec<u8>, buffer: &[u8]) -> Result<bool, String> {
    let read = buffer.len();
    let frame_end = buffer.iter().position(|byte| *byte == b'\n');
    let bytes_to_append = frame_end.unwrap_or(read);
    if payload.len().saturating_add(bytes_to_append) > MAX_FRAME_BYTES {
        return Err(format!(
            "repository coordinator frame exceeds {MAX_FRAME_BYTES} bytes"
        ));
    }
    payload.extend_from_slice(&buffer[..bytes_to_append]);
    Ok(frame_end.is_some())
}
