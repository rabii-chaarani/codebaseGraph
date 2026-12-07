use crate::storage::maintenance::inspection::validation::{
    CleanupMemory, MemoryReservation, ResourceLimit, ValidationIssue,
};

use super::table::{WitnessSlot, WitnessTable};
use std::alloc::Layout;

mod fixed;

/// Exact requested join workspace for the caller's retained key type.
pub(crate) fn witness_join_requested_bytes<K: Copy>(
    capacity: usize,
) -> Result<usize, ValidationIssue> {
    let layout = layout::<K>(capacity)?;
    fixed::floor::<K>()?
        .checked_add(layout.size())
        .ok_or(ValidationIssue::Overflow)
}

pub(super) fn reserve<K: Copy>(
    memory: &CleanupMemory,
    capacity: usize,
) -> Result<MemoryReservation, ValidationIssue> {
    let total = witness_join_requested_bytes::<K>(capacity)?;
    let slots = layout::<K>(capacity)?.size();
    let floor = total.checked_sub(slots).ok_or(ValidationIssue::Overflow)?;
    Ok(memory.reserve(floor)?)
}

pub(super) fn layout<K: Copy>(capacity: usize) -> Result<Layout, ValidationIssue> {
    if capacity == 0 {
        return Err(ValidationIssue::Resource(ResourceLimit::CeilingExceeded));
    }
    Layout::array::<WitnessSlot<K>>(capacity).map_err(|_| ValidationIssue::Overflow)
}
