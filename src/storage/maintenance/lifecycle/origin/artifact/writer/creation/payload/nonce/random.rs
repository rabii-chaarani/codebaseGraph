use crate::error::NativeError;

pub(in crate::storage::maintenance::lifecycle::origin::artifact::writer::creation::payload) fn generate(
) -> Result<[u8; 32], NativeError> {
    let mut nonce = [0; 32];
    getrandom::fill(&mut nonce)
        .map_err(|_| NativeError::InvalidInput("artifact_origin_nonce_unavailable".into()))?;
    if nonce == [0; 32] {
        return Err(NativeError::InvalidInput(
            "artifact_origin_zero_nonce".into(),
        ));
    }
    Ok(nonce)
}
