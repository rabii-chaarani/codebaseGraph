use super::{invalid, FixedControlError};

#[derive(serde::Deserialize)]
struct Metadata {
    backend: String,
    format_version: u64,
}

pub(super) fn verify(bytes: &[u8]) -> Result<(), FixedControlError> {
    let metadata: Metadata = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    if metadata.backend != "disk_bm25_v1" || metadata.format_version != 1 {
        return Err(invalid());
    }
    Ok(())
}
