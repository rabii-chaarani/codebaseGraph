use super::{Input, ReplayWitnesses, ValidationIssue, WitnessEvent, WitnessSlot};

pub(super) fn retain<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    slot: &mut WitnessSlot<R::Key>,
    event: WitnessEvent<R::Key>,
) -> Result<(), ValidationIssue> {
    slot.expected_count = slot
        .expected_count
        .checked_add(1)
        .ok_or(ValidationIssue::Overflow)?;
    for position in 0..4 {
        if let Some(key) = event.fields[position + 1] {
            if (slot.expected[position].is_none() || event.ordinal < slot.ordinal[position])
                && !input.empty(key)?
            {
                slot.expected[position] = Some(key);
                slot.ordinal[position] = event.ordinal;
            }
        }
    }
    Ok(())
}
