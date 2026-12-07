use crate::storage::maintenance::inspection::validation::{ValidationIssue, WitnessEvent};

use super::super::super::table::WitnessSlot;
use super::{largest, Input, Ordering, ReplayWitnesses, WitnessTable};

mod distinct;

pub(super) fn observe<R: ReplayWitnesses + ?Sized>(
    input: &Input<'_, R>,
    table: &mut WitnessTable<R::Key>,
    event: WitnessEvent<R::Key>,
    hash: [u8; 32],
    lower: Option<(u64, R::Key)>,
    selected: &mut usize,
) -> Result<(), ValidationIssue> {
    let key = event.fields[0].ok_or(ValidationIssue::Schema)?;
    if !distinct::accept(input, table, (event.domain, key), lower, *selected)? {
        return Ok(());
    }
    if *selected < table.capacity {
        table.put(*selected, WitnessSlot::key(event, hash)?);
        *selected += 1;
    } else {
        let last = largest(input, table, table.capacity)?;
        if input.order((event.domain, key), table.get(last).address())? == Ordering::Less {
            table.put(last, WitnessSlot::key(event, hash)?);
        }
    }
    Ok(())
}
