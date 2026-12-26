use crate::storage::maintenance::inspection::validation::{ReplayWitnesses, ValidationIssue};

use super::{Input, WitnessSlot};

pub(super) fn require<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    slot: WitnessSlot<R::Key>,
) -> Result<(), ValidationIssue> {
    if slot.native_count != 1 || slot.expected_count == 0 {
        return Err(ValidationIssue::RawRowsDiffer);
    }
    for position in 0..4 {
        let native = slot.native[position].ok_or(ValidationIssue::RawRowsDiffer)?;
        let equal = if let Some(expected) = slot.expected[position] {
            input.equal(native, expected)?
        } else {
            input.empty(native)?
        };
        if !equal {
            return Err(ValidationIssue::RawRowsDiffer);
        }
    }
    Ok(())
}
