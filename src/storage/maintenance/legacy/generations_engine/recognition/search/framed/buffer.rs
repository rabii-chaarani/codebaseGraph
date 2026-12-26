use super::{CleanupMemory, FixedControlError};
use crate::storage::maintenance::collection::budget::ReservedBytes;

const RECORD_BYTES: usize = 65536;

pub(super) fn reserve(memory: &CleanupMemory) -> Result<ReservedBytes, FixedControlError> {
    memory
        .reserve(RECORD_BYTES)
        .map_err(FixedControlError::Resource)?
        .bytes(RECORD_BYTES)
        .map_err(FixedControlError::Resource)
}
