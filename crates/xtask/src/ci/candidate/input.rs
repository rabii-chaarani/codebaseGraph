use super::{
    super::{MAX_BLOB_SIZE, METADATA_PATHS},
    Blobs,
};
use std::path::Path;

pub(super) fn load(root: &Path) -> Result<Blobs, String> {
    let mut blobs = Blobs::new();
    for path in METADATA_PATHS {
        let bytes = std::fs::read(root.join(path))
            .map_err(|error| format!("could not read release metadata {path}: {error}"))?;
        if bytes.len() as u64 > MAX_BLOB_SIZE {
            return Err(format!(
                "release metadata {path} exceeds the supported size"
            ));
        }
        blobs.insert(path, normalize_crlf_pairs(&bytes));
    }

    Ok(blobs)
}

pub(in crate::ci) fn normalize_crlf_pairs(bytes: &[u8]) -> Vec<u8> {
    let mut normalized = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
            normalized.push(b'\n');
            index += 2;
        } else {
            normalized.push(bytes[index]);
            index += 1;
        }
    }
    normalized
}
