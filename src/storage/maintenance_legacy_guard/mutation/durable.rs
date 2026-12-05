pub(in crate::storage::maintenance_legacy_guard) mod range;

use super::super::super::locks::FixedControlError;
use super::super::super::maintenance_budget::MutationGrant;
use super::super::super::maintenance_controls::{COMMIT_BYTES, INTENT_BYTES};
use super::super::disk::{intent_offset, slot_offset, SELECTOR};
use std::fs::File;

pub(in crate::storage) use range::write_range;

pub(in crate::storage::maintenance_legacy_guard) fn write_intent(
    state: &File,
    bytes: &[u8; INTENT_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_range(state, intent_offset(), bytes, grant)
}

pub(in crate::storage::maintenance_legacy_guard) fn write_slot(
    state: &File,
    index: usize,
    bytes: &[u8],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_range(state, slot_offset(index), bytes, grant)
}

pub(in crate::storage::maintenance_legacy_guard) fn commit_and_clear(
    state: &File,
    bytes: &[u8; COMMIT_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_range(state, SELECTOR, bytes, grant)?;
    clear_intent(state, grant)
}

pub(in crate::storage::maintenance_legacy_guard) fn clear_intent(
    state: &File,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_intent(state, &[0; INTENT_BYTES], grant)
}
