use crate::error::NativeError;

use crate::storage::layout::generation::identifier;

pub(crate) fn fixed_id(text: &str) -> Result<([u8; 128], u8), NativeError> {
    if !identifier::valid(text.as_bytes()) {
        return Err(NativeError::InvalidInput("invalid_generation_id".into()));
    }
    let mut out = [0; 128];
    out[..text.len()].copy_from_slice(text.as_bytes());
    Ok((out, text.len() as u8))
}
