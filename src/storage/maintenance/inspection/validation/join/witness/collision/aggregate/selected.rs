use crate::storage::maintenance::inspection::validation::{
    ReplayWitnesses, ValidationIssue, WitnessEvent,
};

use super::{Input, WitnessTable};

pub(super) fn apply<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    table: &mut WitnessTable<R::Key>,
    event: WitnessEvent<R::Key>,
    hash: [u8; 32],
    selected: usize,
) -> Result<(), ValidationIssue> {
    let key = event.fields[0].ok_or(ValidationIssue::Schema)?;
    for index in 0..selected {
        table.probe()?;
        let (domain, existing) = table.get(index).address();
        if domain == event.domain && input.equal(existing, key)? {
            table.apply(input, index, event, hash)?;
            break;
        }
    }
    Ok(())
}
