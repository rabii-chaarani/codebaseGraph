pub(in crate::storage::maintenance::legacy::guard) mod range;

use super::super::disk::{intent_offset, slot_offset, SELECTOR};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::INTENT_BYTES,
};

pub(in crate::storage) use range::write_range;

pub(in crate::storage::maintenance::legacy::guard) fn write_intent(
    state: &File,
    bytes: &[u8; INTENT_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_range(state, intent_offset(), bytes, grant)
}

pub(in crate::storage::maintenance::legacy::guard) fn write_slot(
    state: &File,
    index: usize,
    bytes: &[u8],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_range(state, slot_offset(index), bytes, grant)
}

pub(in crate::storage::maintenance::legacy::guard) fn commit_and_clear(
    state: &File,
    bytes: &[u8; COMMIT_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_range(state, SELECTOR, bytes, grant)?;
    clear_intent(state, grant)
}

pub(in crate::storage::maintenance::legacy::guard) fn clear_intent(
    state: &File,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    write_intent(state, &[0; INTENT_BYTES], grant)
}
