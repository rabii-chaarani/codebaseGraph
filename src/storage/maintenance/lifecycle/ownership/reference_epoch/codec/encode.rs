use sha2::{Digest, Sha256};

use crate::error::NativeError;

use super::super::super::{
    invalid, ReferenceEpochRecord, REFERENCE_EPOCH_MAGIC, REFERENCE_EPOCH_SIZE,
};

pub(in crate::storage::maintenance::lifecycle::ownership) fn encode_reference_epoch(
    record: &ReferenceEpochRecord,
) -> Result<[u8; REFERENCE_EPOCH_SIZE], NativeError> {
    let payload = serde_json::to_vec(record)?;
    if payload.len() > REFERENCE_EPOCH_SIZE - 44 {
        return Err(invalid("reference_epoch_record_oversized"));
    }
    let mut bytes = [0; REFERENCE_EPOCH_SIZE];
    bytes[..8].copy_from_slice(REFERENCE_EPOCH_MAGIC);
    bytes[8..12].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    bytes[12..12 + payload.len()].copy_from_slice(&payload);
    let checksum = Sha256::digest(&bytes[..REFERENCE_EPOCH_SIZE - 32]);
    bytes[REFERENCE_EPOCH_SIZE - 32..].copy_from_slice(&checksum);
    Ok(bytes)
}
