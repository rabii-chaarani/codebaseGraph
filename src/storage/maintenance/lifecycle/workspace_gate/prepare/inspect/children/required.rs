use crate::storage::locks::FixedControlError;

use super::super::super::super::errors::fixed_invalid;
use super::Intent;

pub(super) fn check(intent: &Intent) -> Result<(), FixedControlError> {
    let present = intent.spec.present;
    if intent.terminal.is_some()
        && (present & 0x7f != 0x7f || present & (1 << 8) == 0 || present & (1 << 13) == 0)
    {
        return Err(fixed_invalid());
    }
    Ok(())
}
