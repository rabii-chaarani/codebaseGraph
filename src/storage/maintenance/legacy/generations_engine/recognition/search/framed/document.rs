use super::{CleanupMemory, FixedControlError};
use crate::storage::maintenance::legacy::generations_engine::invalid;

#[derive(serde::Deserialize)]
struct Document {
    id: String,
    node_type: String,
    index_order: u64,
    layer: String,
}

pub(super) fn validate(bytes: &[u8], memory: &CleanupMemory) -> Result<(), FixedControlError> {
    let _floor = memory
        .reserve(131072)
        .map_err(FixedControlError::Resource)?;
    let doc: Document = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    let _ = (&doc.id, &doc.node_type, doc.index_order);
    if !matches!(doc.layer.as_str(), "semantic" | "syntax") {
        return Err(invalid());
    }
    Ok(())
}
