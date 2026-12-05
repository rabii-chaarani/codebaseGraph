use super::super::super::super::locks::{FixedControlError, FixedControlProblem};
use super::super::super::super::maintenance_controls::decode_slot;
use super::super::{image::RECORD_BYTES, Record};
use super::decode;

pub(in crate::storage::maintenance_legacy_guard) fn decode_payload(
    slot: &[u8],
    version: u64,
) -> Result<Record, FixedControlError> {
    decode(&slot[56..56 + RECORD_BYTES], version)
}

pub(in crate::storage::maintenance_legacy_guard) fn validate_slot(
    slot: &[u8],
    nonce: &[u8; 32],
    version: u64,
    expected_digest: Option<[u8; 32]>,
) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let fact = decode_slot(slot, nonce).map_err(|_| invalid())?;
    if fact.payload_len != RECORD_BYTES
        || expected_digest.is_some_and(|expected| fact.digest != expected)
    {
        return Err(invalid());
    }
    decode_payload(slot, version).map(|_| ())
}
