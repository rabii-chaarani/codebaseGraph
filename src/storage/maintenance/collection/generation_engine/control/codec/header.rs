use crate::storage::locks::FixedControlError;

use super::super::format::MAGIC;
use super::super::RESET_INTENT;
use super::invalid_wire;
use super::CONTROL_BYTES;

pub(super) fn validate(b: &[u8]) -> Result<(), FixedControlError> {
    if b.len() != CONTROL_BYTES
        || &b[..8] != MAGIC
        || b[8] > RESET_INTENT
        || b[9] > 12
        || b[11..16].iter().chain(b[216..224].iter()).any(|v| *v != 0)
        || b[24..56].iter().all(|v| *v == 0)
        || b[56..88].iter().all(|v| *v == 0)
    {
        return Err(invalid_wire());
    }

    Ok(())
}
