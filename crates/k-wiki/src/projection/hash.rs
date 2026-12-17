use super::*;
pub(super) fn stable_json_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, ProjectionStoreError> {
    Ok(serde_json::to_vec_pretty(value)?)
}

pub(super) fn stable_bundle_hash(
    projection_bytes: &[u8],
    search_bytes: Option<&[u8]>,
    dependency_index: &BundleDependencyIndex,
) -> Result<String, ProjectionStoreError> {
    let mut hasher = Sha256::new();
    hasher.update(projection_bytes);
    hasher.update(stable_json_bytes(dependency_index)?);
    if let Some(search_bytes) = search_bytes {
        hasher.update(search_bytes);
    }
    Ok(hex_bytes(hasher.finalize().as_slice()))
}

pub(super) fn stable_output_hash(projection_bytes: &[u8], search_bytes: Option<&[u8]>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(projection_bytes);
    if let Some(search_bytes) = search_bytes {
        hasher.update(search_bytes);
    }
    hex_bytes(hasher.finalize().as_slice())
}

pub(super) fn hex_digest(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex_bytes(hasher.finalize().as_slice())
}

pub(super) fn hex_bytes(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}
