use super::super::super::MAGIC;
use super::{invalid, FixedControlError, BYTES, CURSOR_BYTES};
use crate::storage::maintenance::legacy::generations_engine::RESET;
use crate::storage::maintenance::legacy::guard::checked;

pub(super) fn validate(bytes: &[u8; BYTES]) -> Result<(), FixedControlError> {
    if &bytes[..8] != MAGIC
        || !checked(bytes)
        || bytes[8] > 1
        || bytes[9] > RESET
        || bytes[10] > 128
        || bytes[11] > 1
        || bytes[14..16]
            .iter()
            .chain(&bytes[872 + CURSOR_BYTES..BYTES - 32])
            .any(|byte| *byte != 0)
    {
        return Err(invalid());
    }
    Ok(())
}
