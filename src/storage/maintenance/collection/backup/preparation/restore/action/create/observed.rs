use crate::storage::maintenance::collection::backup::{
    changed, creator, marker_wire, BackupPreparationState, FixedControlError, RootedDirectory,
};

use super::{Bound, Request};
mod target;

pub(super) fn resume(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    bound: &mut Bound,
) -> Result<Option<RootedDirectory>, FixedControlError> {
    let saved = state.created.take();
    let Some(destination) = target::open(bound, saved.is_some())? else {
        return Ok(None);
    };
    let control = &mut bound.control;
    let epoch = request.expected.counter();
    if saved
        .as_ref()
        .is_some_and(|saved| destination.identity() != saved.directory)
    {
        return Err(changed());
    }
    let stamp = creator(&destination, control.record, &marker_wire(control.record))?;
    if saved
        .as_ref()
        .is_some_and(|saved| stamp != saved.marker || epoch != saved.epoch)
    {
        return Err(changed());
    }
    control.record.stage = 2;
    control.record.destination = destination.identity();
    control.epoch = epoch;
    Ok(Some(destination))
}
