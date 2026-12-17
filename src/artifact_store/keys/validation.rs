use crate::error::NativeError;
const ARTIFACT_KEY_BYTES: usize = 32;
const ARTIFACT_KEY_HEX_LEN: usize = ARTIFACT_KEY_BYTES * 2;

pub(in crate::artifact_store) fn validate_artifact_key(
    artifact_key: &str,
) -> Result<(), NativeError> {
    if artifact_key.len() != ARTIFACT_KEY_HEX_LEN {
        return Err(NativeError::InvalidInput(format!(
            "artifact key must be {ARTIFACT_KEY_HEX_LEN} hex characters"
        )));
    }
    if !lower_hex(artifact_key) {
        return Err(NativeError::InvalidInput(
            "artifact key must be lowercase hexadecimal".to_string(),
        ));
    }
    Ok(())
}

pub(in crate::artifact_store) fn is_valid_artifact_prefix(prefix: &str) -> bool {
    prefix.len() == 2 && lower_hex(prefix)
}
pub(in crate::artifact_store) fn lower_hex(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| matches!(byte,b'0'..=b'9'|b'a'..=b'f'))
}
