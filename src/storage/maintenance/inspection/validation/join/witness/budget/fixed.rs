use crate::storage::maintenance::inspection::validation::{ValidationIssue, WitnessEvent};

use super::{WitnessSlot, WitnessTable};

pub(super) fn floor<K: Copy>() -> Result<usize, ValidationIssue> {
    let slot_workspace = std::mem::size_of::<WitnessSlot<K>>()
        .checked_mul(6)
        .ok_or(ValidationIssue::Overflow)?;
    std::mem::size_of::<WitnessTable<K>>()
        .checked_add(slot_workspace)
        .and_then(|n| n.checked_add(std::mem::size_of::<WitnessEvent<K>>() * 3))
        .and_then(|n| n.checked_add(1024))
        .ok_or(ValidationIssue::Overflow)
}
