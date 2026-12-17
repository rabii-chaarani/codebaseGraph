use super::*;

pub(super) fn name(artifact_key: &str, nonce: &[u8; 32]) -> String {
    format!(".tmp-{artifact_key}-{}", hex_lower(nonce))
}
pub(super) fn create(
    root: &RootedDirectory,
    artifact_key: &str,
) -> Result<(String, RootedDirectory, File), NativeError> {
    let mut nonce = [0; 32];
    getrandom::fill(&mut nonce)
        .map_err(|_| NativeError::InvalidInput("artifact_creation_nonce_unavailable".into()))?;
    let temp_name = name(artifact_key, &nonce);
    let temp = root.create_directory(temp_name.as_bytes())?;
    let payload = match temp.create_new(ENVELOPE_FILE_NAME.as_bytes()) {
        Ok(file) => file,
        Err(error) => {
            let _ = root.remove_empty_directory(temp_name.as_bytes(), temp.identity());
            return Err(error.into());
        }
    };
    Ok((temp_name, temp, payload))
}
pub(super) fn created(
    _temp: &RootedDirectory,
    payload: &File,
) -> Result<crate::storage::locks::FileIdentity, NativeError> {
    let identity = file_identity(payload)?;
    #[cfg(test)]
    producer_hook("created", _temp);
    Ok(identity)
}
