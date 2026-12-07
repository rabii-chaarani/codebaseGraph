use super::super::super::super::super::{invalid, FixedControlError};
use super::BoundSlot;
use crate::storage::maintenance::{collection::candidate::idle_control_cursor, MaintenanceCursor};

pub(super) fn cursor(slot: &BoundSlot) -> Result<MaintenanceCursor, FixedControlError> {
    idle_control_cursor(slot.metadata.payload().ok_or_else(invalid)?, slot.scope)
        .map_err(|_| invalid())?
        .ok_or_else(invalid)
}

pub(super) fn check_empty_stream(slot: &BoundSlot) -> Result<(), FixedControlError> {
    if slot.metadata.stream_len() != 0 {
        return Err(invalid());
    }
    Ok(())
}
