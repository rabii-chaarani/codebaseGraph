use crate::error::NativeError;

pub(crate) fn component(bytes: &[u8]) -> bool {
    !bytes.is_empty()
        && bytes.len() <= 128
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(*b, b'-' | b'_'))
}
pub(crate) fn fixed_id(text: &str) -> Result<([u8; 128], u8), NativeError> {
    if !component(text.as_bytes()) {
        return Err(NativeError::InvalidInput("invalid_generation_id".into()));
    }
    let mut out = [0; 128];
    out[..text.len()].copy_from_slice(text.as_bytes());
    Ok((out, text.len() as u8))
}
