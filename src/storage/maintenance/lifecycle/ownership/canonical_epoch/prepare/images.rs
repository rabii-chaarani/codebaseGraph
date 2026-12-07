use crate::storage::locks::FixedControlError;

use super::super::super::{ReferenceEpochRecord, REFERENCE_EPOCH_SIZE};

mod fixed;

pub(super) fn write(
    expected: &ReferenceEpochRecord,
    next: u64,
    images: &mut [u8],
) -> Result<(), FixedControlError> {
    let (before, after) = images.split_at_mut(REFERENCE_EPOCH_SIZE);
    fixed::encode(expected, before)?;
    let mut updated = expected.clone();
    updated.counter = next;
    fixed::encode(&updated, after)
}
