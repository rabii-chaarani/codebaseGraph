use super::super::{image::RECORD_BYTES, Record};
use super::decode;
use crate::storage::maintenance::lifecycle::controls::decode_slot;
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};

pub(in crate::storage::maintenance::legacy::guard) fn decode_payload(
    slot: &[u8],
    version: u64,
) -> Result<Record, FixedControlError> {
    decode(&slot[56..56 + RECORD_BYTES], version)
}

pub(in crate::storage::maintenance::legacy::guard) fn validate_slot(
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
