use super::super::super::{AdmissionError, CleanupMemory, ReservedBytes};
use super::PreparedControlUpdate;
use crate::storage::maintenance::lifecycle::controls::{COMMIT_BYTES, INTENT_BYTES, SLOT_BYTES};

pub(super) fn reserve(memory: &CleanupMemory) -> Result<ReservedBytes, AdmissionError> {
    let size = SLOT_BYTES + INTENT_BYTES + COMMIT_BYTES;
    memory
        .reserve(size + std::mem::size_of::<PreparedControlUpdate>())
        .map_err(AdmissionError::Resource)?
        .bytes(size)
        .map_err(AdmissionError::Resource)
}

pub(super) fn fields(bytes: &mut [u8]) -> (&mut [u8], &mut [u8], &mut [u8]) {
    let (slot, rest) = bytes.split_at_mut(SLOT_BYTES);
    let (intent, commit) = rest.split_at_mut(INTENT_BYTES);
    (slot, intent, commit)
}
