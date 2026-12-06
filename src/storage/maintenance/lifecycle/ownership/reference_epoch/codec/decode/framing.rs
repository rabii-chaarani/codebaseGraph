use crate::error::NativeError;

use super::super::super::super::{invalid, REFERENCE_EPOCH_MAGIC, REFERENCE_EPOCH_SIZE};

pub(super) fn payload_length(bytes: &[u8; REFERENCE_EPOCH_SIZE]) -> Result<usize, NativeError> {
    let length = bytes[8..12]
        .try_into()
        .map_err(|_| invalid("reference_epoch_length_invalid"))?;
    Ok(u32::from_le_bytes(length) as usize)
}

pub(super) fn valid_header(bytes: &[u8; REFERENCE_EPOCH_SIZE], length: usize) -> bool {
    &bytes[..8] == REFERENCE_EPOCH_MAGIC && length <= REFERENCE_EPOCH_SIZE - 44
}
